//! Sorting and normalization of imports (Style Guide: "Imports"). Each `use` item of a group and each
//! name of a list import moves together with its comments, so the formatter places them as in any other
//! source.

use super::groups::{group_range, item_containers, item_groups, item_range, item_start, semicolon};
use super::line_if_alone;
use super::sort::VersionName;
use crate::comments::{
    TriviaStop, comments_ending_line_end, has_comments, is_comment_kind, is_line_comment,
    post_comments_end, trivia_end,
};
use crate::layout::list::list_items_cast;
use crate::syntax_utils::last_token;
use crate::syntax_utils::{has_attrs, has_rustfmt_skip};
use ra_ap_syntax::ast::{HasName, Path, Use, UseTree, UseTreeList};
use ra_ap_syntax::{AstNode, SourceFile, SyntaxKind, TextRange, TextSize};

/// One edit per group of imports that changes
pub(super) fn import_edits(file: &SourceFile, source: &str) -> Vec<(TextRange, String)> {
    let mut edits = Vec::new();
    for container in item_containers(file) {
        for group in item_groups(&container, Use::cast) {
            if group.iter().any(has_rustfmt_skip) {
                continue;
            }
            let (range, text) = group_text(source, &group);
            if source[range] != text {
                edits.push((range, text));
            }
        }
    }
    edits
}

/// `{}` or `::{{}}` with no path before it, without comments; removed (Style Guide: "Normalisation").
/// `a::{}` imports `a` (a trait for its methods), so it stays.
fn is_empty_tree(tree: &UseTree) -> bool {
    tree.syntax()
        .ancestors()
        .filter_map(UseTree::cast)
        .all(|t| t.path().is_none())
        && is_empty_list_tree(tree)
}

fn is_empty_list_tree(tree: &UseTree) -> bool {
    tree.path().is_none()
        && tree.use_tree_list().is_some_and(|list| {
            !has_comments(list.syntax()) && list.use_trees().all(|t| is_empty_list_tree(&t))
        })
}

fn is_self(tree: &UseTree) -> bool {
    tree.use_tree_list().is_none()
        && tree.path().is_some_and(|path| {
            path.qualifier().is_none()
                && path.segment().is_some_and(|s| {
                    s.coloncolon_token().is_none()
                        && s.name_ref().is_some_and(|n| n.self_token().is_some())
                })
        })
}

/// The only item when the braces are dropped, `a::{b}` -> `a::b`, unless commented. `a::{self}`
/// keeps them: `a` would also import a function or a macro `a`.
fn unwrapped_item(list: &UseTreeList) -> Option<UseTree> {
    if has_comments(list.syntax()) {
        return None;
    }
    let mut trees = list.use_trees().filter(|tree| !is_empty_tree(tree));
    match (trees.next(), trees.next()) {
        (Some(tree), None) if !is_self(&tree) => Some(tree),
        _ => None,
    }
}

/// The variants are in their order (Style Guide): `self` and `super` first, globs and lists last;
/// `crate` and the leading `::` follow `super` as in rustfmt
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Segment {
    SelfKw,
    Super,
    Crate,
    Name(VersionName),
    Glob,
    List(Vec<UseKey>),
}

/// The segments (`a::b::{c, d}` is `a`, `b`, `{c, d}`) and the alias of the last one; a prefix
/// sorts first, the alias decides last: `a`, `a as b`, `a::b`
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct UseKey {
    segments: Vec<Segment>,
    alias: Option<VersionName>,
}

struct Normalized {
    key: UseKey,
    text: String,
}

fn push_path_segments(path: &Path, segments: &mut Vec<Segment>) {
    if let Some(qualifier) = path.qualifier() {
        push_path_segments(&qualifier, segments);
    }
    let segment = path.segment().unwrap();
    if segment.coloncolon_token().is_some() {
        // The leading `::` in `::std`
        segments.push(Segment::Name(VersionName::new("")));
    }
    segments.push(match segment.name_ref() {
        Some(name) if name.self_token().is_some() => Segment::SelfKw,
        Some(name) if name.super_token().is_some() => Segment::Super,
        Some(name) if name.crate_token().is_some() => Segment::Crate,
        Some(name) => Segment::Name(VersionName::new(&name.to_string())),
        None => Segment::Name(VersionName::new(&segment.syntax().text().to_string())),
    });
}

fn splice(source: &str, outer: TextRange, inner: TextRange, replacement: &str) -> String {
    let before = &source[TextRange::new(outer.start(), inner.start())];
    let after = &source[TextRange::new(inner.end(), outer.end())];
    format!("{before}{replacement}{after}")
}

fn normalize(source: &str, tree: &UseTree) -> Normalized {
    let range = tree.syntax().text_range();
    let mut segments = Vec::new();
    let mut alias = tree.rename().map(|rename| match rename.name() {
        Some(name) => VersionName::new(&name.to_string()),
        None => VersionName::new("_"),
    });
    match tree.path() {
        Some(path) => push_path_segments(&path, &mut segments),
        // `::{a, b}`
        None if tree.coloncolon_token().is_some() => {
            segments.push(Segment::Name(VersionName::new("")))
        }
        None => {}
    }
    if tree.star_token().is_some() {
        segments.push(Segment::Glob);
    }
    let text = match tree.use_tree_list() {
        None => source[range].to_string(),
        Some(list) => {
            let list_text = match unwrapped_item(&list) {
                Some(item) => {
                    let item = normalize(source, &item);
                    segments.extend(item.key.segments);
                    alias = item.key.alias;
                    item.text
                }
                None => {
                    let (keys, text) = sorted_list(source, &list);
                    segments.push(Segment::List(keys));
                    text
                }
            };
            splice(source, range, list.syntax().text_range(), &list_text)
        }
    };
    Normalized {
        key: UseKey { segments, alias },
        text,
    }
}

/// Its leading trivia from `start`, and its separator with the post comments up to `end`
struct ListEntry {
    tree: Normalized,
    start: TextSize,
    range: TextRange,
    end: TextSize,
    has_comma: bool,
    line_comment: Option<TextSize>,
}

/// `{a, b}` sorted, without empty items, and the sort keys of the items. Each item moves with its
/// leading and post comments; comments after `{` and in front of `}` stay.
fn sorted_list(source: &str, list: &UseTreeList) -> (Vec<UseKey>, String) {
    let open = list.l_curly_token().unwrap();
    let close = list.r_curly_token().unwrap();
    let drop_empty = !has_comments(list.syntax());
    let mut entries = Vec::new();
    let mut before = comments_ending_line_end(&open);
    let opener = TextRange::new(open.text_range().end(), before.text_range().end());
    let mut line_comment = is_line_comment(&before);
    for item in list_items_cast(list.syntax(), |t: UseTree| t) {
        let tree = item.frag;
        let end = post_comments_end(&last_token(tree.syntax()).unwrap(), SyntaxKind::COMMA);
        let start = std::mem::replace(&mut before, end.clone())
            .text_range()
            .end();
        if drop_empty && is_empty_tree(&tree) {
            continue;
        }
        entries.push(ListEntry {
            tree: normalize(source, &tree),
            start,
            range: tree.syntax().text_range(),
            end: end.text_range().end(),
            has_comma: item.comma.is_some(),
            line_comment: is_line_comment(&end).then(|| end.text_range().start()),
        });
    }
    let closer = TextRange::new(before.text_range().end(), close.text_range().start());
    entries.sort_by(|a, b| a.tree.key.cmp(&b.tree.key));

    let mut out = format!("{{{}", &source[opener]);
    let mut keys = Vec::new();
    let count = entries.len();
    for (i, entry) in entries.into_iter().enumerate() {
        let mut text = format!(
            "{}{}",
            &source[TextRange::new(entry.start, entry.range.start())],
            entry.tree.text
        );
        let post = &source[TextRange::new(entry.range.end(), entry.end)];
        // The item last in the source has no comma: it goes behind its comments, in front of a line
        // comment
        let add_comma = !entry.has_comma && i + 1 < count;
        let split = entry
            .line_comment
            .filter(|_| add_comma)
            .map_or(post.len(), |start| usize::from(start - entry.range.end()));
        text.push_str(&post[..split]);
        if add_comma {
            text.push(',');
        }
        text.push_str(&post[split..]);
        push_after(&mut out, &text, line_comment);
        line_comment = entry.line_comment.is_some();
        keys.push(entry.tree.key);
    }
    push_after(&mut out, &source[closer], line_comment);
    out.push('}');
    (keys, out)
}

fn push_after(out: &mut String, text: &str, line_comment: bool) {
    let indent = text.len() - text.trim_start().len();
    if line_comment && !text[..indent].contains('\n') {
        out.push('\n');
    }
    out.push_str(text);
}

/// `use a::{};` is removed, unless it has attributes or comments in it or after it on its line
fn is_removed(item: &Use) -> bool {
    let semicolon = semicolon(item);
    let start = item_start(item).text_range().start();
    !has_attrs(item)
        && item.use_tree().is_some_and(|tree| is_empty_tree(&tree))
        && trivia_end(&semicolon, None, TriviaStop::OwnLine) == semicolon
        && !item
            .syntax()
            .descendants_with_tokens()
            .any(|e| is_comment_kind(e.kind()) && e.text_range().start() >= start)
}

/// The range and sorted text of the group; if all items are removed and the group is alone on its
/// line, the line goes too
fn group_text(source: &str, group: &[Use]) -> (TextRange, String) {
    let mut range = group_range(group);
    let mut items: Vec<Normalized> = group
        .iter()
        .filter(|item| !is_removed(item))
        .map(|item| {
            let tree = item.use_tree().unwrap();
            let normalized = normalize(source, &tree);
            let text = splice(
                source,
                item_range(item),
                tree.syntax().text_range(),
                &normalized.text,
            );
            Normalized { text, ..normalized }
        })
        .collect();
    if items.is_empty() {
        range = line_if_alone(source, range);
    }
    items.sort_by(|a, b| a.key.cmp(&b.key));
    let lines: Vec<String> = items.into_iter().map(|item| item.text).collect();
    (range, lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::rewrite::rewrite_source;
    use ra_ap_syntax::{Edition, SourceFile};

    fn rewrite(source: &str) -> Option<String> {
        let file = SourceFile::parse(source, Edition::CURRENT);
        assert!(file.errors().is_empty());
        rewrite_source(&Config::default(), &file.tree(), source)
    }

    #[test]
    fn sorted_source_is_kept() {
        assert_eq!(rewrite("use a;\nuse b::{c, d};\n\nuse a;\n"), None);
    }

    #[test]
    fn group_sorted_with_trailing_comments() {
        assert_eq!(
            rewrite("// first\nuse c; // c\nuse b;\n\nuse a;\n").unwrap(),
            "// first\nuse b;\nuse c; // c\n\nuse a;\n"
        );
    }

    #[test]
    fn doc_comments_and_attributes_move_with_item() {
        assert_eq!(
            rewrite("use c;\n/// b\n#[cfg(x)]\nuse b;\nuse a;\n").unwrap(),
            "use a;\n/// b\n#[cfg(x)]\nuse b;\nuse c;\n"
        );
        // A doc comment ending the line of a `;` belongs to the next item
        assert_eq!(
            rewrite("use b;\nuse a; /// f\nfn f() {}\n").unwrap(),
            "use a;\nuse b; /// f\nfn f() {}\n"
        );
        assert_eq!(rewrite("use b;\n#[macro_use]\nuse a;\n"), None);
    }

    #[test]
    fn comma_added_behind_block_comment() {
        assert_eq!(
            rewrite("use x::{b, a /* a */};").unwrap(),
            "use x::{ a /* a */,b,};"
        );
    }

    #[test]
    fn line_comment_ends_the_line() {
        assert_eq!(
            rewrite("use x::{b, a // a\n};").unwrap(),
            "use x::{ a ,// a\nb,\n};"
        );
        assert_eq!(
            rewrite("use x::{c, // c\n b, a};").unwrap(),
            "use x::{ a,\n b,c, // c\n};"
        );
    }

    #[test]
    fn normalized() {
        assert_eq!(rewrite("use a::{b::{c}};").unwrap(), "use a::b::c;");
        assert_eq!(rewrite("use {c, {}};").unwrap(), "use c;");
        assert_eq!(rewrite("use ::{{}, {}};\nuse c;").unwrap(), "use c;");
        // The path in front of an empty list is imported: `a::{}` may bring a trait into scope
        assert_eq!(rewrite("use a::{};"), None);
        assert_eq!(rewrite("use a::{{}};").unwrap(), "use a::{};");
        assert_eq!(
            rewrite("use a::{c, b::{}};").unwrap(),
            "use a::{ b::{},c,};"
        );
        assert_eq!(rewrite("use a::{self};"), None);
        assert_eq!(rewrite("use a::{ /* c */ b};"), None);
    }

    #[test]
    fn removed_line_goes() {
        assert_eq!(
            rewrite("use a;\nuse {};\n\nfn f() {}\n").unwrap(),
            "use a;\n\nfn f() {}\n"
        );
        assert_eq!(rewrite("use {}; // kept\n"), None);
        // With its indentation
        assert_eq!(
            rewrite("fn f() {\n    use {};\n    g();\n}\n").unwrap(),
            "fn f() {\n    g();\n}\n"
        );
        // Code in front of it on its line: the line stays, the comment below stays on its own line
        assert_eq!(
            rewrite("fn f() {\n    g(); use {};\n    // c\n}\n").unwrap(),
            "fn f() {\n    g(); \n    // c\n}\n"
        );
    }

    #[test]
    fn skipped_code_unchanged() {
        assert_eq!(rewrite("#[rustfmt::skip]\nuse a::{c, b};\n"), None);
        assert_eq!(
            rewrite("#[rustfmt::skip]\nfn f() {\n    use b;\n    use a;;\n}\n"),
            None
        );
        assert_eq!(
            rewrite("#[rustfmt::skip]\nmod m {\n    use b;\n    use {};\n}\n"),
            None
        );
        // A skipped item ends a group, as `#[macro_use]` does
        assert_eq!(rewrite("use c;\n#[rustfmt::skip]\nuse b;\nuse a;\n"), None);
    }
}
