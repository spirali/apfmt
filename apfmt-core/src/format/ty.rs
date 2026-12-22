//! Types

use super::expr::format_expr;
use super::expr_list::single_item_separator;
use super::format_unsupported_kind;
use super::path::format_path;
use super::seq::format_seq;
use crate::format::common::format_repeat;
use crate::formatter::Edge::Comma;
use crate::formatter::{Builder, Formatter, Frag};
use crate::layout::list::{Delimiters, FlatLimit, ListLayout, delimited_list, list_items_cast};
use ra_ap_syntax::AstNode;
use ra_ap_syntax::SyntaxToken;
use ra_ap_syntax::ast::{ArrayType, ParenType, RetType, SliceType, TupleType, Type};

/// `-> T`, broken only as a last resort, after the parameters (`) -> Result<A, B>`)
pub(super) fn format_ret_type(fmt: &Formatter, ret_type: RetType) -> Frag {
    fmt.keep_together(format_seq(fmt, ret_type.syntax()))
}

/// `(A, B)`, `(A,)` or `()`, kept on one line if possible
fn format_tuple_type(fmt: &Formatter, ty: TupleType) -> Frag {
    let fields = list_items_cast(ty.syntax(), |t| format_type(fmt, t));
    let layout = ListLayout::tall(FlatLimit::MaxWidth)
        .trailing_separator(single_item_separator(fields.len()));
    let delims = Delimiters::parens_of(ty.syntax());
    fmt.keep_together(delimited_list(fmt, &delims, &fields, layout))
}

/// `[T]`
fn format_slice_type(fmt: &Formatter, ty: SliceType) -> Frag {
    let inner = format_type(fmt, ty.ty().unwrap());
    Delimiters::brackets_of(ty.syntax()).enclose(fmt, inner)
}

/// `[T; N]`
fn format_array_type(fmt: &Formatter, ty: ArrayType) -> Frag {
    let value = format_type(fmt, ty.ty().unwrap());
    let len = format_expr(fmt, ty.const_arg().unwrap().expr().unwrap());
    format_repeat(fmt, ty.syntax(), value, ty.semicolon_token().unwrap(), len)
}

/// `(T)`, e.g. `&(dyn A + B)`
fn format_paren_type(fmt: &Formatter, ty: ParenType) -> Frag {
    let inner = format_type(fmt, ty.ty().unwrap());
    Delimiters::parens_of(ty.syntax()).enclose(fmt, inner)
}

/// `: Type`: on the line of `:` in any layout that fits with `room` columns after it, otherwise
/// on the next line, block-indented (as rustfmt; the Style Guide tries the next line first)
pub(super) fn format_type_annotation(
    fmt: &Formatter,
    colon: SyntaxToken,
    ty: Type,
    room: u32,
) -> Frag {
    let colon = fmt.token(colon, Comma);
    let ty = format_type(fmt, ty);
    let same = Builder::concat(fmt, [colon.clone(), ty.clone()]);
    let next = Builder::concat(fmt, [colon, fmt.indented_line(ty)]);
    fmt.fits_or(Some(same.clone()), room, fmt.alt_frag(same, next))
}

pub(super) fn format_type(fmt: &Formatter, ty: Type) -> Frag {
    match ty {
        Type::PathType(ty) => format_path(fmt, ty.path().unwrap()),
        Type::TupleType(ty) => format_tuple_type(fmt, ty),
        Type::SliceType(ty) => format_slice_type(fmt, ty),
        Type::ArrayType(ty) => format_array_type(fmt, ty),
        Type::ParenType(ty) => format_paren_type(fmt, ty),
        // `&'a mut T`, `*const T`, `impl A + B`, `dyn A + B` (`dyn` may be missing before edition
        // 2018), `unsafe extern "C" fn(A) -> B`, `for<'a> fn(&'a T)`, `!`, `_`
        Type::RefType(_)
        | Type::PtrType(_)
        | Type::ImplTraitType(_)
        | Type::DynTraitType(_)
        | Type::FnPtrType(_)
        | Type::ForType(_)
        | Type::NeverType(_)
        | Type::InferType(_) => format_seq(fmt, ty.syntax()),
        ty => format_unsupported_kind(fmt, ty.syntax()),
    }
}
