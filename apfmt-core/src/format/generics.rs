//! Generic parameters, trait bounds and `where` clauses

use super::attr::format_with_attrs;
use super::path::format_name_ref;
use super::seq::{format_seq, format_seq_breaking_after, format_seq_in_delimiters};
use crate::format::common::format_lifetime;
use crate::formatter::Edge::Word;
use crate::formatter::{Builder, Formatter, Frag};
use crate::layout::chain::{infix_chain, operator_chain, unindented_infix_chain};
use crate::layout::list::{
    Delimiters, FlatLimit, ListItem, ListLayout, TrailingSeparator, delimited_list, keyword_list,
    list_items_cast,
};
use ra_ap_syntax::ast::{
    ForBinder, GenericParam, GenericParamList, TypeBound, TypeBoundList, UseBoundGenericArg,
    UseBoundGenericArgs, WhereClause, WherePred,
};
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, T};

/// `<'a, T: Clone, const N: usize>`, kept on one line if possible (Style Guide)
pub(super) fn format_generic_param_list(fmt: &Formatter, list: GenericParamList) -> Frag {
    let params = list_items_cast(list.syntax(), |p| format_generic_param(fmt, p));
    format_angle_list(fmt, list.syntax(), &params)
}

/// Generic parameters or arguments: on one line, or one per line; kept on one line if possible
/// ("avoid breaking lines in types where possible", Style Guide)
pub(super) fn format_angle_list(fmt: &Formatter, node: &SyntaxNode, items: &[ListItem]) -> Frag {
    let delims = Delimiters::angles_of(node);
    fmt.keep_together(delimited_list(
        fmt,
        &delims,
        items,
        ListLayout::tall(FlatLimit::MaxWidth),
    ))
}

/// `for<'a> `, broken only as a last resort: the bound or type after it breaks first
pub(super) fn format_for_binder(fmt: &Formatter, binder: ForBinder) -> Frag {
    let mut builder = Builder::new(fmt);
    builder.push_token(binder.for_token().unwrap(), Word);
    let params = format_generic_param_list(fmt, binder.generic_param_list().unwrap());
    builder.push(fmt.keep_together(params));
    fmt.followed_by_space(builder.into_frag())
}

/// `'a: 'b`, `T: Bound = Default` or `const N: usize = 3`
fn format_generic_param(fmt: &Formatter, param: GenericParam) -> Frag {
    format_with_attrs(fmt, &param, true, || format_seq(fmt, param.syntax()))
}

/// `A + B + 'a`: on one line, or broken before every `+`; kept on one line if possible
pub(super) fn format_type_bound_list(fmt: &Formatter, list: TypeBoundList) -> Frag {
    let (first, rest) = type_bound_operands(fmt, &list);
    fmt.keep_together(infix_chain(fmt, first, &rest))
}

/// As `format_type_bound_list`, but `+` at the indentation of the first bound (supertraits: `trait
/// A:` / `    B` / `    + C`)
pub(super) fn format_unindented_type_bound_list(fmt: &Formatter, list: TypeBoundList) -> Frag {
    let (first, rest) = type_bound_operands(fmt, &list);
    fmt.keep_together(unindented_infix_chain(fmt, first, &rest))
}

fn type_bound_operands(fmt: &Formatter, list: &TypeBoundList) -> (Frag, Vec<(Frag, Frag)>) {
    operator_chain(fmt, list.syntax(), SyntaxKind::PLUS, |node| {
        format_type_bound(fmt, TypeBound::cast(node).unwrap())
    })
}

/// `'a`, `use<'a, T>`, `?Sized`, `for<'a> Fn(&'a T)`, `~const Trait`, `[const] Trait` or `async
/// Fn()`, in its source parentheses: `(FnOnce() -> R) + Send`
fn format_type_bound(fmt: &Formatter, bound: TypeBound) -> Frag {
    match Delimiters::try_parens_of(bound.syntax()) {
        Some(parens) => parens.enclose(fmt, format_seq_in_delimiters(fmt, bound.syntax())),
        None => format_seq(fmt, bound.syntax()),
    }
}

/// `<'a, T>` of a `use` bound
pub(super) fn format_use_bound_generic_args(fmt: &Formatter, args: UseBoundGenericArgs) -> Frag {
    let items = list_items_cast(args.syntax(), |arg| match arg {
        UseBoundGenericArg::Lifetime(lifetime) => format_lifetime(fmt, lifetime),
        UseBoundGenericArg::NameRef(name_ref) => format_name_ref(fmt, name_ref),
    });
    format_angle_list(fmt, args.syntax(), &items)
}

/// `where` / `    T: Clone,` on its own lines; `trailing` says what follows its last predicate
pub(super) fn format_where_clause(
    fmt: &Formatter,
    clause: WhereClause,
    trailing: TrailingSeparator,
) -> Frag {
    let predicates = list_items_cast(clause.syntax(), |p| format_where_pred(fmt, p));
    keyword_list(fmt, clause.where_token().unwrap(), &predicates, trailing)
}

/// `T: Clone + Copy`, `for<'a> &'a T: Trait` or `'a: 'b`; bounds that do not fit move to the next
/// line (as rustfmt): `F:` / `    Fn(&'a u8) -> u8,`
fn format_where_pred(fmt: &Formatter, pred: WherePred) -> Frag {
    format_seq_breaking_after(fmt, pred.syntax(), &[T![:]])
}
