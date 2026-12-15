//! Rewrites of the source before it is formatted: changes of the code beyond its layout, e.g. sorting
//! imports and modules. The result is parsed again and formatted like any other source.

mod empty_where;
mod groups;
mod imports;
mod modules;
mod redundant_tokens;
mod sort;

use crate::config::Config;
use ra_ap_syntax::{SourceFile, TextRange, TextSize};

/// `None` if none of them changes it
pub(crate) fn rewrite_source(config: &Config, file: &SourceFile, source: &str) -> Option<String> {
    let mut edits = imports::import_edits(file, source);
    if config.reorder_modules {
        edits.extend(modules::module_edits(file, source));
    }
    // A stray `;` between sorted items is dropped by the edit of their group (`use a; ; use b;`)
    let in_group = |range: &TextRange| edits.iter().any(|(r, _)| r.contains_range(*range));
    let redundant: Vec<_> = redundant_tokens::redundant_token_edits(file, source)
        .into_iter()
        .filter(|(range, _)| !in_group(range))
        .collect();
    edits.extend(redundant);
    edits.extend(empty_where::empty_where_edits(file, source));
    apply_edits(source, edits)
}

/// The ranges do not overlap; `None` without edits
fn apply_edits(source: &str, mut edits: Vec<(TextRange, String)>) -> Option<String> {
    if edits.is_empty() {
        return None;
    }
    edits.sort_by_key(|(range, _)| range.start());
    let mut out = String::with_capacity(source.len());
    let mut pos = 0;
    for (range, text) in edits {
        out.push_str(&source[pos..usize::from(range.start())]);
        out.push_str(&text);
        pos = range.end().into();
    }
    out.push_str(&source[pos..]);
    Some(out)
}

/// The whole line of `range` with its line break when nothing else is on it, otherwise `range`
pub(super) fn line_if_alone(source: &str, range: TextRange) -> TextRange {
    let blank = [' ', '\t'];
    let before = &source[..usize::from(range.start())];
    let indent = before.len() - before.trim_end_matches(blank).len();
    let after = &source[usize::from(range.end())..];
    let rest = after.len() - after.trim_start_matches(blank).len();
    let line_start = before.len() - indent;
    let line_end = usize::from(range.end()) + rest;
    let alone = (line_start == 0 || before[..line_start].ends_with('\n'))
        && source[line_end..].starts_with('\n');
    if !alone {
        return range;
    }
    let size = |n: usize| TextSize::from(n as u32);
    TextRange::new(size(line_start), size(line_end + 1))
}
