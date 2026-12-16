//! Groups of consecutive items that are sorted, `use` or `mod name;`; each item moves with its
//! attributes, doc comments and the comments ending its line

use crate::comments::{
    comments_ending_line_end, count_newlines, is_code_kind, is_comment_kind, tokens_between,
};
use crate::syntax_utils::{first_token, last_token};
use crate::syntax_utils::{is_skipped, is_sortable_item, next_token};
use ra_ap_syntax::ast::HasAttrs;
use ra_ap_syntax::{AstNode, SourceFile, SyntaxKind, SyntaxNode, SyntaxToken, TextRange};

/// The nodes holding items, without the skipped ones
pub(super) fn item_containers(file: &SourceFile) -> impl Iterator<Item = SyntaxNode> {
    file.syntax().descendants().filter(|node| {
        matches!(
            node.kind(),
            SyntaxKind::SOURCE_FILE | SyntaxKind::STMT_LIST | SyntaxKind::ITEM_LIST
        ) && !is_skipped(node)
    })
}

/// The items accepted by `cast`; one that must not move is a group of its own
pub(super) fn item_groups<N: HasAttrs>(
    container: &SyntaxNode,
    cast: impl Fn(SyntaxNode) -> Option<N>,
) -> Vec<Vec<N>> {
    let mut groups: Vec<Vec<N>> = Vec::new();
    let mut children = container.children().peekable();
    while let Some(child) = children.next() {
        let Some(item) = cast(child) else {
            continue;
        };
        let sortable = is_sortable_item(&item);
        let mut group = vec![item];
        while sortable
            && let Some(next) = children.peek().and_then(|node| cast(node.clone()))
            && is_sortable_item(&next)
            && is_same_group(group.last().unwrap(), &next)
        {
            group.push(next);
            children.next();
        }
        groups.push(group);
    }
    groups
}

fn is_in_doc_comment(token: &SyntaxToken) -> bool {
    token
        .parent()
        .is_some_and(|node| node.kind() == SyntaxKind::DOC_COMMENT)
}

/// Its first doc comment, attribute or code token; plain comments in front of them stay
pub(super) fn item_start(item: &impl AstNode) -> SyntaxToken {
    std::iter::successors(first_token(item.syntax()), next_token)
        .find(|t| is_code_kind(t.kind()) || is_in_doc_comment(t))
        .unwrap()
}

/// On the next line, or on the same line without comments; a blank or comment line starts a new
/// group (as in rustfmt)
fn is_same_group(prev: &impl AstNode, next: &impl AstNode) -> bool {
    let start = item_start(next);
    let mut newlines = 0;
    let mut comments = false;
    for t in
        std::iter::successors(next_token(&semicolon(prev)), next_token).take_while(|t| *t != start)
    {
        if is_comment_kind(t.kind()) {
            comments = true;
            if newlines > 0 {
                return false;
            }
        }
        newlines += count_newlines(&t);
    }
    newlines == 1 || (newlines == 0 && !comments)
}

/// From its first doc comment, attribute or code token to the comments ending the line of its `;`,
/// which move with it; a doc comment there belongs to the next item
pub(super) fn item_range(item: &impl AstNode) -> TextRange {
    let semicolon = semicolon(item);
    let line_end = comments_ending_line_end(&semicolon);
    let end = tokens_between(&semicolon, &line_end)
        .take_while(|t| !is_in_doc_comment(t))
        .filter(|t| *t == semicolon || is_comment_kind(t.kind()))
        .last()
        .unwrap();
    TextRange::new(
        item_start(item).text_range().start(),
        end.text_range().end(),
    )
}

pub(super) fn group_range(group: &[impl AstNode]) -> TextRange {
    TextRange::new(
        item_range(&group[0]).start(),
        item_range(group.last().unwrap()).end(),
    )
}

pub(super) fn semicolon(item: &impl AstNode) -> SyntaxToken {
    last_token(item.syntax()).unwrap()
}
