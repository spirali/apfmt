//! Transformation of the Rust syntax tree into a doc, one module per syntax category

mod attr;
mod chain;
mod closure;
mod common;
mod control;
mod expr;
mod expr_list;
mod generics;
mod item;
mod macros;
mod pat;
mod path;
mod seq;
mod stmt;
mod ty;

use self::attr::format_attr;
use self::item::format_item;
use crate::comments::{
    comment_follows, first_code_token, is_code_kind, newlines_after, next_code_token,
};
use crate::formatter::Edge::Word;
use crate::formatter::{Builder, Formatter, Frag};
use crate::syntax_utils::next_token;
use crate::syntax_utils::{first_token, last_token};
use ra_ap_syntax::ast::{HasAttrs, HasModuleItem};
use ra_ap_syntax::{AstNode, NodeOrToken, SourceFile, SyntaxKind, SyntaxNode, SyntaxToken};

/// Given to `emit` in chunks of finished lines: a chunk ends before a top-level item, so `emit` can
/// render it and clear the arena
pub(crate) fn format_source_file(fmt: &Formatter, node: &SourceFile, mut emit: impl FnMut(Frag)) {
    let mut builder = Builder::new(fmt);
    let mut first = first_token(node.syntax());
    // Both include their last line break
    while let Some(token) = first.clone().filter(|t| is_file_header(t.kind())) {
        let text = token.text().trim_end();
        builder.push(fmt.text_lines(text, Word));
        first = next_token(&token);
        // Pushed without a cursor, so the line breaks after it are placed here
        let more = comment_follows(&token) || next_code_token(&token).is_some();
        let newlines = u32::from(text.len() < token.text().len()) + newlines_after(&token);
        if first.as_ref().is_some_and(|t| is_file_header(t.kind())) {
            builder.push_newline();
        } else if newlines > 1 && more && fmt.config().blank_lines_upper_bound > 0 {
            builder.push_blank_line();
        }
    }
    // No token precedes the comments at the start of the file
    builder.push_comments_from(first);
    // The chunk before is emitted before `format` runs, whose docs must survive the clearing
    let mut push_line = |builder: &mut Builder, format: &dyn Fn() -> Frag| {
        if !builder.is_empty() {
            builder.flush_trivia_and_end_line();
        }
        if let Some(lines) = builder.split_off_finished_lines() {
            emit(lines);
        }
        builder.push(format());
    };
    for attr in node.attrs() {
        push_line(&mut builder, &|| format_attr(fmt, attr.clone()));
    }
    for child in node.items() {
        push_line(&mut builder, &|| format_item(fmt, child.clone()));
    }
    builder.flush_trivia();
    assert!(builder.cursor().is_none());
    emit(builder.into_frag());
}

/// `#!...` or `---` ... `---`
fn is_file_header(kind: SyntaxKind) -> bool {
    matches!(kind, SyntaxKind::SHEBANG | SyntaxKind::FRONTMATTER)
}

/// The caller places the leading comments and attributes
fn first_token_after_attrs(node: &SyntaxNode) -> SyntaxToken {
    node.children_with_tokens()
        .find(|e| is_code_kind(e.kind()) && e.kind() != SyntaxKind::ATTR)
        .and_then(|e| match e {
            NodeOrToken::Token(token) => Some(token),
            NodeOrToken::Node(node) => first_token(&node),
        })
        .unwrap()
}

/// Copied from the source, reindented, without the leading comments and attributes
pub(super) fn format_reindented(fmt: &Formatter, node: &SyntaxNode) -> Frag {
    let (first, last) = (first_token_after_attrs(node), last_token(node).unwrap());
    fmt.reindented_range(&first, &last, Word, Word)
}

/// `format_reindented`, recorded as not supported because of `what`
pub(super) fn format_unsupported(
    fmt: &Formatter,
    node: &SyntaxNode,
    what: impl Into<String>,
) -> Frag {
    let first = first_token_after_attrs(node);
    fmt.unsupported(&first, &last_token(node).unwrap(), what.into())
}

/// With the attributes of `node`, which are lost otherwise
pub(super) fn format_unsupported_with_attrs(
    fmt: &Formatter,
    node: &SyntaxNode,
    what: impl Into<String>,
) -> Frag {
    fmt.unsupported(
        &first_code_token(node),
        &last_token(node).unwrap(),
        what.into(),
    )
}

/// E.g. `MACRO_EXPR`
pub(super) fn format_unsupported_kind(fmt: &Formatter, node: &SyntaxNode) -> Frag {
    format_unsupported(fmt, node, format!("{:?}", node.kind()))
}
