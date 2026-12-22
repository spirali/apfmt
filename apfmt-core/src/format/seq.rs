//! Nodes whose children are formatted in source order, without a choice between layouts

use super::common::{format_lifetime, format_name};
use super::expr::format_expr;
use super::format_unsupported_kind;
use super::generics::{format_for_binder, format_type_bound_list, format_use_bound_generic_args};
use super::item::{format_abi, format_param_list, format_use_tree_list, format_visibility};
use super::pat::format_pat;
use super::path::{format_generic_arg_list, format_name_ref, format_path};
use super::ty::{format_ret_type, format_type};
use crate::comments::is_code_kind;
use crate::formatter::Edge::{self, Close, Comma, Keyword, Open, Operator, Tight, Word};
use crate::formatter::{Builder, Formatter, Frag, NextLine};
use crate::layout::list::Delimiters;
use ra_ap_syntax::ast::{
    Abi, ConstArg, ForBinder, GenericArgList, GenericParam, Lifetime, Literal, Name, NameRef,
    ParamList, Pat, Path, RetType, Type, TypeBoundList, UseBoundGenericArgs, UseTreeList,
    Visibility,
};
use ra_ap_syntax::{AstNode, NodeOrToken, SyntaxKind, SyntaxNode, SyntaxToken, T};

/// The children of `node` one after another, spaced by `token_edges`. A token or a node without a
/// rule is copied and recorded as unsupported, never left out.
pub(super) fn format_seq(fmt: &Formatter, node: &SyntaxNode) -> Frag {
    format_seq_breaking_after(fmt, node, &[])
}

/// As `format_seq`, but a node following one of `tokens` moves to the next line, block-indented, if
/// it does not fit (RhsBreak): `name:` / `    Type`
pub(super) fn format_seq_breaking_after(
    fmt: &Formatter,
    node: &SyntaxNode,
    tokens: &[SyntaxKind],
) -> Frag {
    let attrs_placed = has_placed_attrs(node.kind());
    debug_assert!(
        !attrs_placed
            || (node.children())
                .filter(|child| child.kind() == SyntaxKind::ATTR)
                .all(|attr| fmt.was_placed(&attr)),
        "attributes not placed: {node}"
    );
    let keep = |kind| !(attrs_placed && kind == SyntaxKind::ATTR);
    format_children(fmt, node, keep, tokens)
}

/// As `format_seq`, without the `( )` or `< >` of `node`, for `Delimiters::enclose`
pub(super) fn format_seq_in_delimiters(fmt: &Formatter, node: &SyntaxNode) -> Frag {
    let keep = |kind| !matches!(kind, T!['('] | T![')'] | T![<] | T![>]);
    format_children(fmt, node, keep, &[])
}

/// Its attributes are placed by `format_with_attrs`
fn has_placed_attrs(node: SyntaxKind) -> bool {
    use SyntaxKind::{PARAM, RECORD_FIELD, RECORD_PAT_FIELD, REST_PAT, SELF_PARAM, TUPLE_FIELD};
    GenericParam::can_cast(node)
        || matches!(
            node,
            PARAM | RECORD_FIELD | RECORD_PAT_FIELD | REST_PAT | SELF_PARAM | TUPLE_FIELD
        )
}

fn format_children(
    fmt: &Formatter,
    node: &SyntaxNode,
    keep: impl Fn(SyntaxKind) -> bool,
    break_after: &[SyntaxKind],
) -> Frag {
    let mut builder = Builder::new(fmt);
    let mut may_break = false;
    let children = node
        .children_with_tokens()
        .filter(|child| is_code_kind(child.kind()) && keep(child.kind()));
    for child in children {
        let breaks_next = break_after.contains(&child.kind());
        let frag = match child {
            NodeOrToken::Token(token) => format_seq_token(fmt, node.kind(), token),
            NodeOrToken::Node(child) => format_seq_node(fmt, node.kind(), child),
        };
        builder.push(if may_break && !frag.is_empty() {
            fmt.same_or_indented_line(frag, NextLine::InOrder)
        } else {
            frag
        });
        may_break = breaks_next;
    }
    builder.into_frag()
}

fn format_seq_token(fmt: &Formatter, parent: SyntaxKind, token: SyntaxToken) -> Frag {
    match token_edges(parent, token.kind()) {
        Some((start, end)) => fmt.token_with_edges(token, start, end),
        None => {
            let what = format!("{:?} in {parent:?}", token.kind());
            fmt.unsupported(&token, &token, what)
        }
    }
}

fn token_edges(parent: SyntaxKind, token: SyntaxKind) -> Option<(Edge, Edge)> {
    use SyntaxKind::{
        ASSOC_TYPE_ARG, CONST_PARAM, DYN_TRAIT_TYPE, FN_PTR_TYPE, IDENT_PAT, IMPL_TRAIT_TYPE,
        INFER_TYPE, LIFETIME_PARAM, LITERAL_PAT, MUT_RESTRICTION, NEVER_TYPE, PARAM, PTR_TYPE,
        RECORD_FIELD, RECORD_PAT_FIELD, REF_PAT, REF_TYPE, RENAME, REST_PAT, RET_TYPE, SELF_PARAM,
        TYPE_ANCHOR, TYPE_BOUND, TYPE_PARAM, USE_TREE, VISIBILITY, VISIBILITY_INNER, WHERE_PRED,
        WILDCARD_PAT,
    };
    Some(match (parent, token) {
        (REF_TYPE | REF_PAT | SELF_PARAM, T![&])
        | (USE_TREE, T![::])
        | (PTR_TYPE, T![*])
        | (LITERAL_PAT, T![-])
        | (TYPE_BOUND, T![~] | T![?]) => (Tight, Tight),
        (REF_TYPE | REF_PAT | IDENT_PAT | SELF_PARAM, T![mut])
        | (VISIBILITY_INNER, T![in])
        | (RECORD_FIELD, T![unsafe])
        | (IDENT_PAT, T![ref])
        | (PTR_TYPE, T![mut] | T![const])
        | (CONST_PARAM, T![const])
        | (TYPE_BOUND, T![const] | T![async])
        | (IMPL_TRAIT_TYPE, T![impl])
        | (DYN_TRAIT_TYPE, T![dyn]) => (Word, Keyword),
        // `[const] Trait`
        (TYPE_BOUND, T!['[']) => (Open, Open),
        (TYPE_BOUND, T![']']) => (Close, Keyword),
        (FN_PTR_TYPE, T![unsafe] | T![fn])
        | (TYPE_BOUND, T![use])
        | (NEVER_TYPE, T![!])
        | (INFER_TYPE | WILDCARD_PAT, T![_])
        | (REST_PAT, T![..])
        | (RENAME, T![as] | T![_])
        | (TYPE_ANCHOR, T![as])
        | (USE_TREE, T![*])
        | (VISIBILITY, T![pub])
        | (MUT_RESTRICTION, T![mut]) => (Word, Word),
        (
            TYPE_PARAM | LIFETIME_PARAM | CONST_PARAM | PARAM | SELF_PARAM | RECORD_FIELD
            | RECORD_PAT_FIELD | WHERE_PRED,
            T![:],
        ) => (Comma, Comma),
        (TYPE_PARAM | CONST_PARAM | ASSOC_TYPE_ARG | RECORD_FIELD, T![=])
        | (IDENT_PAT, T![@])
        | (RET_TYPE, T![->]) => (Operator, Operator),
        _ => return None,
    })
}

fn format_seq_node(fmt: &Formatter, parent: SyntaxKind, node: SyntaxNode) -> Frag {
    match node.kind() {
        SyntaxKind::ABI => format_abi(fmt, Abi::cast(node).unwrap()),
        SyntaxKind::CONST_ARG => format_expr(fmt, ConstArg::cast(node).unwrap().expr().unwrap()),
        SyntaxKind::FOR_BINDER => format_for_binder(fmt, ForBinder::cast(node).unwrap()),
        SyntaxKind::GENERIC_ARG_LIST => {
            format_generic_arg_list(fmt, GenericArgList::cast(node).unwrap())
        }
        SyntaxKind::LIFETIME => {
            let lifetime = format_lifetime(fmt, Lifetime::cast(node).unwrap());
            if parent == SyntaxKind::REF_TYPE {
                // `&'a [T]`
                fmt.followed_by_space(lifetime)
            } else {
                lifetime
            }
        }
        SyntaxKind::LITERAL => fmt.token(Literal::cast(node).unwrap().token(), Word),
        // `mut(crate)`, spaced as a visibility
        SyntaxKind::MUT_RESTRICTION => fmt.followed_by_space(format_seq(fmt, &node)),
        SyntaxKind::NAME => format_name(fmt, Name::cast(node).unwrap()),
        SyntaxKind::NAME_REF => format_name_ref(fmt, NameRef::cast(node).unwrap()),
        SyntaxKind::PATH => format_path(fmt, Path::cast(node).unwrap()),
        SyntaxKind::RENAME => format_seq(fmt, &node),
        SyntaxKind::PARAM_LIST => format_param_list(fmt, ParamList::cast(node).unwrap()),
        SyntaxKind::RET_TYPE => format_ret_type(fmt, RetType::cast(node).unwrap()),
        SyntaxKind::TYPE_BOUND_LIST => {
            let list = TypeBoundList::cast(node).unwrap();
            // `T:`
            if list.bounds().next().is_none() {
                return Frag::empty();
            }
            format_type_bound_list(fmt, list)
        }
        SyntaxKind::USE_BOUND_GENERIC_ARGS => {
            format_use_bound_generic_args(fmt, UseBoundGenericArgs::cast(node).unwrap())
        }
        SyntaxKind::USE_TREE_LIST => format_use_tree_list(fmt, UseTreeList::cast(node).unwrap()),
        SyntaxKind::VISIBILITY => format_visibility(fmt, Visibility::cast(node).unwrap()),
        // `(crate)`, `(in path)`
        SyntaxKind::VISIBILITY_INNER => {
            Delimiters::parens_of(&node).enclose(fmt, format_seq_in_delimiters(fmt, &node))
        }
        kind if Pat::can_cast(kind) => format_pat(fmt, Pat::cast(node).unwrap()),
        kind if Type::can_cast(kind) => format_type(fmt, Type::cast(node).unwrap()),
        _ => format_unsupported_kind(fmt, &node),
    }
}

#[cfg(test)]
mod tests {
    use super::format_seq;
    use crate::config::Config;
    use crate::formatter::Formatter;
    use ra_ap_syntax::ast::{Fn, Param};
    use ra_ap_syntax::{AstNode, Edition, SourceFile};

    #[test]
    fn children_without_a_rule_are_copied_and_recorded() {
        let parse = SourceFile::parse("fn f() {}", Edition::Edition2024);
        let function = parse.syntax_node().descendants().find_map(Fn::cast);
        let config = Config::default();
        let fmt = Formatter::new(&config);
        let frag = format_seq(&fmt, function.unwrap().syntax());
        let unsupported = fmt.take_unsupported();
        let what = unsupported.iter().map(|u| u.what.as_str());
        assert_eq!(what.collect::<Vec<_>>(), ["FN_KW in FN", "BLOCK_EXPR"]);
        let mut out = String::new();
        fmt.render_into(frag, &mut out);
        assert_eq!(out, "fn f() {}");
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "attributes not placed: #[a] x: u8")]
    fn skipped_attributes_must_be_placed() {
        let parse = SourceFile::parse("fn f(#[a] x: u8) {}", Edition::Edition2024);
        let param = parse.syntax_node().descendants().find_map(Param::cast);
        let config = Config::default();
        format_seq(&Formatter::new(&config), param.unwrap().syntax());
    }
}
