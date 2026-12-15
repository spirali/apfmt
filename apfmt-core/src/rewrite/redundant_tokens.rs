//! Removal of tokens without meaning (as in rustfmt): the stray `;` in a block, `;;` or `g();;`, and
//! the `:` of an empty bound list, `trait A: {}` or `fn f<T:>()`

use super::line_if_alone;
use crate::syntax_utils::{is_redundant_token, is_skipped};
use ra_ap_syntax::{AstNode, SourceFile, TextRange};

/// The edits that remove them, but in skipped code (`#[rustfmt::skip]`); a token alone on its line
/// is removed with its line
pub(super) fn redundant_token_edits(file: &SourceFile, source: &str) -> Vec<(TextRange, String)> {
    file.syntax()
        .descendants_with_tokens()
        .filter_map(|element| element.into_token())
        .filter(|token| {
            is_redundant_token(token) && !token.parent().is_some_and(|p| is_skipped(&p))
        })
        .map(|token| (line_if_alone(source, token.text_range()), String::new()))
        .collect()
}
