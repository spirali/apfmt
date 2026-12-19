//! Macro calls and macro definitions (`macro_rules!`)

use super::attr::format_cfg_predicate;
use super::common::format_name;
use super::control::format_match_arm_list;
use super::expr::{format_expr, plain_stmt_list, single_line_block_expr};
use super::expr_list::{format_array, format_expr_list, is_simple_expr};
use super::format_reindented;
use super::item::format_item_list;
use super::pat::pat_layouts;
use super::path::format_path;
use super::stmt::format_transcriber_block;
use crate::comments::{has_comments, is_code_kind};
use crate::formatter::Edge::{BraceClose, BraceOpen, Close, Open, Operator, Tight, Word};
use crate::formatter::{Builder, Formatter, Frag};
use crate::layout::head::HeadLayouts;
use crate::layout::list::{Delimiters, TrailingSeparator};
use crate::syntax_utils::{
    MacroArgs, MacroRule, macro_rules_rules, macro_token_tree, parse_cfg_predicate,
    parse_macro_args, parse_transcriber,
};
use crate::syntax_utils::{first_token, last_token};
use ra_ap_syntax::ast::{
    ArgList, BlockExpr, Expr, HasName, ItemList, MacroCall, MacroRules, NameRef, Pat, StmtList,
};
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode};

/// `name!(args)`, `name![args]` or `name! { tokens }`: arguments that parse as expressions are laid
/// out as call arguments or an array, the arms of `cfg_select!` as those of a `match`; others are
/// kept as in the source
pub(super) fn format_macro_call(fmt: &Formatter, call: &MacroCall) -> Frag {
    let mut builder = Builder::new(fmt);
    builder.push(format_path(fmt, call.path().unwrap()));
    builder.push(fmt.token_with_edges(call.excl_token().unwrap(), Tight, Word));
    builder.push(format_token_tree(fmt, call));
    if call.semicolon_token().is_some() {
        builder.push_separator(SyntaxKind::SEMICOLON);
    }
    builder.into_frag()
}

/// The trailing separator of the macro's own list is kept as in the source (the macro may reject or
/// require it), except in `vec!`; those of the lists in it too, unless the macro takes expressions
fn format_token_tree(fmt: &Formatter, call: &MacroCall) -> Frag {
    let tree = &call.token_tree().unwrap();
    let close = last_token(tree.syntax()).unwrap();
    let edition = fmt.config().edition;
    let name = macro_name(call);
    let name = name.as_ref().map(|name| name.text());
    let keep_source = !name.is_some_and(|name| takes_exprs(fmt, name));
    let parsed = fmt.format_reparsed(
        |placeholders| parse_macro_args(tree, edition, placeholders),
        |args| match args {
            MacroArgs::List(args) => fmt.with_source_trailing_separators(keep_source, || {
                format_expr_list(
                    fmt,
                    args.syntax(),
                    &Delimiters::parens_of(args.syntax()),
                    fmt.config().fn_call_width,
                    |layout| {
                        let lines = format_string_lines(call, &args);
                        let trailing = TrailingSeparator::as_in_source(args.syntax());
                        layout.trailing_separator(trailing).lines_if(lines)
                    },
                )
            }),
            MacroArgs::Array(array) => fmt.with_source_trailing_separators(keep_source, || {
                let trailing = if name == Some("vec") {
                    TrailingSeparator::IfVertical
                } else {
                    TrailingSeparator::as_in_source(array.syntax())
                };
                format_array(fmt, array, |layout| layout.trailing_separator(trailing))
            }),
            MacroArgs::CfgArms(arms) => {
                format_match_arm_list(fmt, &arms, |pat| cfg_arm_predicate_layouts(fmt, pat))
            }
        },
    );
    match parsed {
        Some(frag) => frag.with_cursor(close),
        None => Delimiters::of_token_tree(tree).format_reindented(fmt),
    }
}

/// `_`, or the predicate `pat` is the placeholder of
fn cfg_arm_predicate_layouts(fmt: &Formatter, pat: Pat) -> HeadLayouts {
    let token = first_token(pat.syntax()).unwrap();
    let predicate = (fmt.placeholders().get(&token))
        .and_then(|p| parse_cfg_predicate(&p.source, fmt.config().edition));
    match predicate {
        Some(predicate) => {
            let frag = format_cfg_predicate(fmt, predicate).with_cursor(token);
            HeadLayouts::other(fmt.keep_together(frag))
        }
        None => pat_layouts(fmt, pat),
    }
}

/// `macro_rules! name { rules }`: each rule on its own line with `;` (as rustfmt), the matchers
/// copied, the transcribers formatted. Otherwise copied as a whole.
pub(super) fn format_macro_rules(fmt: &Formatter, item: &MacroRules) -> Frag {
    let tree = item.token_tree().unwrap();
    let Some(rules) = macro_rules_rules(&tree) else {
        return format_reindented(fmt, item.syntax());
    };
    let mut builder = Builder::new(fmt);
    builder.push_token(item.macro_rules_token().unwrap(), Word);
    builder.push(fmt.token_with_edges(item.excl_token().unwrap(), Tight, Word));
    builder.push(format_name(fmt, item.name().unwrap()));
    let rules = rules.iter().map(|rule| format_macro_rule(fmt, rule));
    builder.push(Delimiters::braces_of(tree.syntax()).format_block(fmt, rules));
    builder.into_frag()
}

fn format_macro_rule(fmt: &Formatter, rule: &MacroRule) -> Frag {
    let (eq, gt) = &rule.arrow;
    let mut builder = Builder::new(fmt);
    builder.push(Delimiters::of_token_tree(&rule.matcher).format_reindented(fmt));
    builder.push(fmt.verbatim_range(eq, gt, Operator, Operator));
    builder.push(format_transcriber(fmt, rule));
    builder.push_separator(SyntaxKind::SEMICOLON);
    builder.into_frag()
}

/// Broken items, or statements, or a single hugged block; formatted when it parses with
/// placeholders and `format_macro_bodies` is on, otherwise copied
fn format_transcriber(fmt: &Formatter, rule: &MacroRule) -> Frag {
    let tree = &rule.transcriber;
    let edition = fmt.config().edition;
    let parsed = (fmt.config().format_macro_bodies)
        .then(|| {
            fmt.format_reparsed(
                |placeholders| parse_transcriber(rule, edition, placeholders),
                |node| format_transcriber_body(fmt, node),
            )
        })
        .flatten();
    match parsed {
        Some(frag) => frag.with_cursor(last_token(tree.syntax()).unwrap()),
        None => Delimiters::of_token_tree(tree).format_reindented(fmt),
    }
}

fn format_transcriber_body(fmt: &Formatter, node: SyntaxNode) -> Frag {
    if let Some(list) = ItemList::cast(node.clone()) {
        return format_item_list(fmt, list);
    }
    let body = BlockExpr::cast(node).unwrap();
    match hugged_block(&body) {
        Some((list, block)) => format_hugged_block(fmt, list, block),
        None => format_transcriber_block(fmt, body),
    }
}

/// The block that is all of `body`, `{{ ... }}`, with the statement list of `body`
fn hugged_block(body: &BlockExpr) -> Option<(StmtList, BlockExpr)> {
    let Expr::BlockExpr(block) = single_line_block_expr(body)? else {
        return None;
    };
    plain_stmt_list(&block)?;
    Some((body.stmt_list()?, block))
}

/// `{{ ... }}`: the braces tight around `block` (as rustfmt does in `macro_rules!`)
fn format_hugged_block(fmt: &Formatter, list: StmtList, block: BlockExpr) -> Frag {
    let mut builder = Builder::new(fmt);
    builder.push(fmt.token_with_edges(list.l_curly_token().unwrap(), BraceOpen, Open));
    builder.push(format_expr(fmt, Expr::BlockExpr(block)));
    builder.push(fmt.token_with_edges(list.r_curly_token().unwrap(), Close, BraceClose));
    builder.into_frag()
}

/// Those of the standard library and `log` (as in rustfmt), with the number of arguments in front
/// of the format string
const FORMAT_STRING_MACROS: &[(&str, usize)] = &[
    ("print", 0),
    ("println", 0),
    ("eprint", 0),
    ("eprintln", 0),
    ("format", 0),
    ("format_args", 0),
    ("panic", 0),
    ("unreachable", 0),
    ("todo", 0),
    ("unimplemented", 0),
    ("debug", 0),
    ("error", 0),
    ("info", 0),
    ("warn", 0),
    ("trace", 0),
    ("assert", 1),
    ("debug_assert", 1),
    ("write", 1),
    ("writeln", 1),
    ("assert_eq", 2),
    ("assert_ne", 2),
    ("debug_assert_eq", 2),
    ("debug_assert_ne", 2),
];

/// The numbers of arguments on the lines of a broken format-string macro call (Style Guide): before
/// the format string, the string, and after it; `None` if not applicable or with comments
fn format_string_lines(call: &MacroCall, args: &ArgList) -> Option<Vec<usize>> {
    let name = call.path()?.as_single_name_ref()?;
    let &(_, before) = FORMAT_STRING_MACROS
        .iter()
        .find(|(macro_name, _)| name.text() == *macro_name)?;
    let exprs = args.args().collect::<Vec<_>>();
    if exprs.len() <= before
        || has_comments(args.syntax())
        || !(exprs.iter().enumerate()).all(|(i, e)| i == before || is_simple_expr(e))
    {
        return None;
    }
    let lines = [before, 1, exprs.len() - before - 1];
    Some(lines.into_iter().filter(|&n| n > 0).collect())
}

/// Besides the format-string macros, those whose arguments are known to be expressions (`anyhow`'s
/// `ensure!` is not: it parses its condition token by token)
const EXPR_MACROS: &[&str] = &["vec", "dbg", "anyhow", "bail", "format_err"];

/// The trailing separators of the lists in its arguments are normalized; another macro may match
/// them literally (`[$a:expr]`)
fn takes_exprs(fmt: &Formatter, name: &str) -> bool {
    EXPR_MACROS.contains(&name)
        || FORMAT_STRING_MACROS.iter().any(|&(m, _)| name == m)
        || fmt.config().expr_macros.iter().any(|m| m == name)
}

/// The last segment of the path
fn macro_name(call: &MacroCall) -> Option<NameRef> {
    call.path()?.segment()?.name_ref()
}

/// From the commas outside nested delimiters, so it may be more (closure parameters, generics);
/// `None` for another expression
pub(super) fn macro_argument_count(expr: &Expr) -> Option<usize> {
    if !is_list_macro(expr) {
        return None;
    }
    let tree = macro_token_tree(expr)?;
    let mut count = 0;
    let mut in_argument = false;
    // Nested delimiters are child token trees
    for child in tree.syntax().children_with_tokens() {
        match child.kind() {
            SyntaxKind::COMMA => {
                count += usize::from(in_argument);
                in_argument = false;
            }
            SyntaxKind::L_PAREN
            | SyntaxKind::R_PAREN
            | SyntaxKind::L_BRACK
            | SyntaxKind::R_BRACK => {}
            kind if !is_code_kind(kind) => {}
            _ => in_argument = true,
        }
    }
    Some(count + usize::from(in_argument))
}

fn macro_delimiter(expr: &Expr) -> Option<SyntaxKind> {
    Some(first_token(macro_token_tree(expr)?.syntax())?.kind())
}

/// Laid out as a list, so it may overflow as the last argument of a call
pub(super) fn is_list_macro(expr: &Expr) -> bool {
    matches!(
        macro_delimiter(expr),
        Some(SyntaxKind::L_PAREN | SyntaxKind::L_BRACK)
    )
}

/// Its token tree is copied (reindented) rather than formatted: braces, or arguments that do not
/// parse
pub(super) fn is_copied_macro(fmt: &Formatter, expr: &Expr) -> bool {
    let Some(tree) = macro_token_tree(expr) else {
        return false;
    };
    let edition = fmt.config().edition;
    !fmt.can_reparse(|p| parse_macro_args(&tree, edition, p))
}

/// `vec![a, b]`
pub(super) fn is_array_macro(expr: &Expr) -> bool {
    macro_delimiter(expr) == Some(SyntaxKind::L_BRACK)
}
