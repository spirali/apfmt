//! Helpers on the syntax tree of `ra_ap_syntax`

use rustc_hash::FxHashMap;

use crate::comments::{is_code_kind, line_indentation};
use ra_ap_syntax::ast::{self, HasAttrs, HasModuleItem};
use ra_ap_syntax::{
    AstNode, Edition, NodeOrToken, SourceFile, SyntaxElement, SyntaxError, SyntaxKind, SyntaxNode,
    SyntaxToken, T, TextRange, TextSize,
};

/// As `SyntaxToken::next_token`, which stops at an empty node (`u8:` has an empty bound list)
pub(crate) fn next_token(token: &SyntaxToken) -> Option<SyntaxToken> {
    adjacent_token(token, |e| e.next_sibling_or_token(), first_token)
}

/// As `SyntaxToken::prev_token`, which stops at an empty node
pub(crate) fn prev_token(token: &SyntaxToken) -> Option<SyntaxToken> {
    adjacent_token(token, |e| e.prev_sibling_or_token(), last_token)
}

/// As `SyntaxNode::first_token`, which gives `None` when the node starts with an empty node
pub(crate) fn first_token(node: &SyntaxNode) -> Option<SyntaxToken> {
    edge_token(
        node.first_child_or_token(),
        |e| e.next_sibling_or_token(),
        first_token,
    )
}

/// As `SyntaxNode::last_token`, which gives `None` when the node ends with an empty node
/// (`d(..):` in `C<d(..):>` ends with an empty bound list)
pub(crate) fn last_token(node: &SyntaxNode) -> Option<SyntaxToken> {
    edge_token(
        node.last_child_or_token(),
        |e| e.prev_sibling_or_token(),
        last_token,
    )
}

fn edge_token(
    edge: Option<SyntaxElement>,
    sibling: impl Fn(&SyntaxElement) -> Option<SyntaxElement>,
    of_node: fn(&SyntaxNode) -> Option<SyntaxToken>,
) -> Option<SyntaxToken> {
    std::iter::successors(edge, sibling).find_map(|child| match child {
        NodeOrToken::Token(token) => Some(token),
        NodeOrToken::Node(node) => of_node(&node),
    })
}

fn adjacent_token(
    token: &SyntaxToken,
    sibling: impl Fn(&SyntaxElement) -> Option<SyntaxElement>,
    edge_token: impl Fn(&SyntaxNode) -> Option<SyntaxToken>,
) -> Option<SyntaxToken> {
    let mut element = SyntaxElement::Token(token.clone());
    loop {
        element = sibling(&element).or_else(|| {
            element
                .ancestors()
                .find_map(|node| sibling(&SyntaxElement::Node(node)))
        })?;
        match &element {
            NodeOrToken::Token(token) => return Some(token.clone()),
            NodeOrToken::Node(node) => {
                if let Some(token) = edge_token(node) {
                    return Some(token);
                }
            }
        }
    }
}

pub(crate) fn has_attrs(node: &impl HasAttrs) -> bool {
    node.attrs().next().is_some()
}

/// `#[rustfmt::skip]` among its attributes
pub(crate) fn has_rustfmt_skip(node: &impl HasAttrs) -> bool {
    node.attrs().any(|attr| is_rustfmt_skip(&attr))
}

fn is_rustfmt_skip(attr: &ast::Attr) -> bool {
    let Some(ast::Meta::PathMeta(meta)) = attr.meta() else {
        return false;
    };
    meta.path()
        .is_some_and(|path| path.syntax().text() == "rustfmt::skip")
}

/// `#[macro_use]`, also in a `cfg_attr`, prevents sorting, since the order of the items matters then,
/// and `#[rustfmt::skip]` keeps the item where it is
pub(crate) fn is_sortable_item(item: &impl HasAttrs) -> bool {
    let is_macro_use = |attr: ast::Attr| {
        attr.syntax()
            .descendants_with_tokens()
            .filter_map(NodeOrToken::into_token)
            .any(|token| token.text() == "macro_use")
    };
    !has_rustfmt_skip(item) && !item.attrs().any(is_macro_use)
}

/// `#[rustfmt::skip]` on it or on a node containing it: its source is not to be changed
pub(crate) fn is_skipped(node: &SyntaxNode) -> bool {
    node.ancestors()
        .filter_map(ast::AnyHasAttrs::cast)
        .any(|node| has_rustfmt_skip(&node))
}

pub(crate) fn macro_token_tree(expr: &ast::Expr) -> Option<ast::TokenTree> {
    let ast::Expr::MacroExpr(expr) = expr else {
        return None;
    };
    expr.macro_call()?.token_tree()
}

/// `m! { ... }`: copied; as the only content of a block it is a statement (it may expand to
/// statements), so the block cannot be removed
pub(crate) fn is_brace_macro(expr: &ast::Expr) -> bool {
    macro_token_tree(expr).is_some_and(|tree| tree.l_curly_token().is_some())
}

/// `{ f }(a)`, `match x {}.y`: as a statement the leading block-like expression would end it, so
/// it cannot be put in a block without parentheses
pub(crate) fn starts_with_block_like(expr: &ast::Expr) -> bool {
    let first = first_token(expr.syntax());
    let mut node = expr.clone();
    while let Some(child) = (node.syntax().children())
        .filter_map(ast::Expr::cast)
        .find(|child| first_token(child.syntax()) == first)
    {
        if child.is_block_like() || is_brace_macro(&child) {
            return true;
        }
        node = child;
    }
    false
}

/// Ends its block with `;` (`trailing_semicolon`)
pub(crate) fn is_jump_expr(node: &SyntaxNode) -> bool {
    matches!(
        node.kind(),
        SyntaxKind::RETURN_EXPR | SyntaxKind::BREAK_EXPR | SyntaxKind::CONTINUE_EXPR
    )
}

/// `g();` ending a block
pub(crate) fn trailing_expr_stmt(stmt_list: &ast::StmtList) -> Option<ast::ExprStmt> {
    if stmt_list.tail_expr().is_some() {
        return None;
    }
    match stmt_list.statements().last()? {
        ast::Stmt::ExprStmt(stmt) => Some(stmt),
        _ => None,
    }
}

/// `return;`, `break;` or `continue;` ending a block, whose `;` follows `trailing_semicolon`
pub(crate) fn trailing_jump_stmt(stmt_list: &ast::StmtList) -> Option<ast::ExprStmt> {
    trailing_expr_stmt(stmt_list)
        .filter(|stmt| stmt.expr().is_some_and(|e| is_jump_expr(e.syntax())))
}

fn is_loop_body(stmt_list: &ast::StmtList) -> bool {
    let Some(block) = stmt_list.syntax().parent() else {
        return false;
    };
    block.parent().is_some_and(|parent| {
        matches!(
            parent.kind(),
            SyntaxKind::FOR_EXPR | SyntaxKind::WHILE_EXPR | SyntaxKind::LOOP_EXPR
        )
        // The condition of a `while` may be a block too
        && parent.last_child().as_ref() == Some(&block)
    })
}

/// `expr` ending `stmt_list` gets `;` (`trailing_semicolon`): an assignment at the end of a loop
/// body. Other expressions may lose the inference of their type from the body's `()`
/// (`pending().await`); before edition 2024, the `;` could change when temporaries are dropped.
pub(crate) fn takes_loop_semicolon(
    stmt_list: &ast::StmtList,
    expr: &ast::Expr,
    edition: Edition,
) -> bool {
    let is_assignment = || {
        matches!(expr, ast::Expr::BinExpr(bin)
            if matches!(bin.op_kind(), Some(ast::BinaryOp::Assignment { .. })))
    };
    let is_kept = || {
        ast::AnyHasAttrs::cast(expr.syntax().clone()).is_some_and(|expr| has_rustfmt_skip(&expr))
    };
    edition >= Edition::Edition2024 && is_loop_body(stmt_list) && is_assignment() && !is_kept()
}

/// Removed by `rewrite/redundant_tokens.rs`: a stray `;` in a block (`;;`) or the `:` of an empty
/// bound list (`trait A: {}`, `fn f<T:>()`); `where T:` and `C<f(..):>` keep it, as in rustfmt
pub(crate) fn is_redundant_token(token: &SyntaxToken) -> bool {
    let parent = token.parent().map(|p| p.kind());
    match token.kind() {
        SyntaxKind::SEMICOLON => parent == Some(SyntaxKind::STMT_LIST),
        SyntaxKind::COLON => {
            matches!(
                parent,
                Some(
                    SyntaxKind::TRAIT
                        | SyntaxKind::TYPE_PARAM
                        | SyntaxKind::LIFETIME_PARAM
                        | SyntaxKind::TYPE_ALIAS
                )
            ) && std::iter::successors(token.next_sibling_or_token(), |e| e.next_sibling_or_token())
                .find(|e| is_code_kind(e.kind()))
                .and_then(|e| e.into_node())
                .is_some_and(|node| is_empty_type_bound_list(&node))
        }
        _ => false,
    }
}

pub(crate) fn is_empty_type_bound_list(node: &SyntaxNode) -> bool {
    node.kind() == SyntaxKind::TYPE_BOUND_LIST && node.text().is_empty()
}

/// A `where` without predicates, not followed by a comment, removed by `rewrite/empty_where.rs`
pub(crate) fn is_empty_where_clause(node: &SyntaxNode) -> bool {
    ast::WhereClause::cast(node.clone()).is_some_and(|clause| {
        clause.predicates().next().is_none() && clause.where_token().is_some()
    })
}

/// Tokens of a reparsed tree written as other text: in a `macro_rules!` transcriber, `_x` for `$x`
pub(crate) type Placeholders = FxHashMap<SyntaxToken, Placeholder>;

#[derive(Clone)]
pub(crate) struct Placeholder {
    /// The text it stands for (`$x`)
    pub source: String,
    /// A repetition, `$x:stmt`, `$x:item`, `$x:tt` or an undeclared `$x`: not always an expression
    /// (`;`), so a block around it keeps its braces
    pub may_be_statement: bool,
}

impl Placeholder {
    fn expression(source: String) -> Self {
        Placeholder {
            source,
            may_be_statement: false,
        }
    }
}

pub(crate) struct Reparsed<N> {
    pub node: N,
    pub placeholders: Vec<(SyntaxToken, Placeholder)>,
    pub origin: ReparseOrigin,
}

impl<N> Reparsed<N> {
    pub fn map<M>(self, f: impl FnOnce(N) -> M) -> Reparsed<M> {
        Reparsed {
            node: f(self.node),
            placeholders: self.placeholders,
            origin: self.origin,
        }
    }
}

/// Where the text parsed again comes from: `source`, the token tree in the text it was parsed from,
/// starts at `start` in the new text, which is a copy of it for `exact_len` bytes
#[derive(Clone, Copy)]
pub(crate) struct ReparseOrigin {
    source: TextRange,
    start: TextSize,
    exact_len: TextSize,
}

impl ReparseOrigin {
    /// The range in the text parsed before; the whole token tree after a placeholder of another
    /// length
    pub fn map_range(&self, range: TextRange) -> TextRange {
        let exact = TextRange::at(self.start, self.exact_len);
        match exact.contains_range(range) {
            true => range - self.start + self.source.start(),
            false => self.source,
        }
    }
}

impl<N: AstNode> Reparsed<N> {
    pub fn into_syntax(self) -> Reparsed<SyntaxNode> {
        self.map(|node| node.syntax().clone())
    }
}

/// The arguments of a macro call parsed as the formatter lays them out
pub(crate) enum MacroArgs {
    List(ast::ArgList),
    Array(ast::ArrayExpr),
    /// Of `cfg_select!`, the predicates but `_` replaced by placeholders
    CfgArms(ast::MatchArmList),
}

impl MacroArgs {
    pub fn into_syntax(self) -> SyntaxNode {
        match self {
            MacroArgs::List(args) => args.syntax().clone(),
            MacroArgs::Array(array) => array.syntax().clone(),
            MacroArgs::CfgArms(arms) => arms.syntax().clone(),
        }
    }
}

/// `(...)` as call arguments, `[...]` as an array, the braces of `cfg_select!` as match arms; `None`
/// for other braces or arguments that do not parse
pub(crate) fn parse_macro_args(
    tree: &ast::TokenTree,
    edition: Edition,
    placeholders: &Placeholders,
) -> Option<Reparsed<MacroArgs>> {
    match first_token(tree.syntax())?.kind() {
        SyntaxKind::L_PAREN if has_leading_vert_pattern(tree) => None,
        SyntaxKind::L_PAREN => parse_token_tree::<ast::ArgList>(tree, edition, placeholders)
            .map(|parsed| parsed.map(MacroArgs::List)),
        SyntaxKind::L_BRACK => parse_token_tree::<ast::ArrayExpr>(tree, edition, placeholders)
            .map(|parsed| parsed.map(MacroArgs::Array)),
        SyntaxKind::L_CURLY if is_cfg_select(tree) => {
            parse_cfg_arms(tree, edition, placeholders).map(|parsed| parsed.map(MacroArgs::CfgArms))
        }
        _ => None,
    }
}

/// `matches!(x, | A | B)`: the pattern would parse as a closure, whose formatting changes its tokens
fn has_leading_vert_pattern(tree: &ast::TokenTree) -> bool {
    let call = tree.syntax().parent().and_then(ast::MacroCall::cast);
    let name = call.and_then(|call| call.path()?.segment()?.name_ref());
    let is_matches = name.is_some_and(|name| {
        ["matches", "assert_matches", "debug_assert_matches"].contains(&name.text())
    });
    let mut code = (tree.syntax().children_with_tokens()).filter(|e| is_code_kind(e.kind()));
    is_matches && code.any(|e| e.kind() == T![,]) && code.next().is_some_and(|e| e.kind() == T![|])
}

/// The macro of the standard library; another path may be a macro with its own syntax
fn is_cfg_select(tree: &ast::TokenTree) -> bool {
    let call = tree.syntax().parent().and_then(ast::MacroCall::cast);
    call.and_then(|call| call.path()).is_some_and(|path| {
        matches!(
            path.syntax().text().to_string().trim_start_matches("::"),
            "cfg_select" | "std::cfg_select" | "core::cfg_select"
        )
    })
}

/// `{ predicate => { tokens } predicate => expr, _ => ... }` as match arms
fn parse_cfg_arms(
    tree: &ast::TokenTree,
    edition: Edition,
    placeholders: &Placeholders,
) -> Option<Reparsed<ast::MatchArmList>> {
    let predicates = cfg_arm_predicates(tree, edition, placeholders)?;
    let mut text = String::new();
    let mut substituted = Vec::new();
    let mut first_shift = None;
    for token in tree.syntax().descendants_with_tokens() {
        let Some(token) = token.into_token() else {
            continue;
        };
        let predicate =
            (predicates.iter()).find(|(range, _)| range.contains_range(token.text_range()));
        if let Some((range, predicate)) = predicate {
            if token.text_range().start() == range.start() {
                let placeholder = "_cfg";
                if usize::from(range.len()) != placeholder.len() {
                    first_shift.get_or_insert(text.len());
                }
                let predicate = Placeholder::expression(predicate.clone());
                substituted.push((text.len(), placeholder.len(), predicate));
                text.push_str(placeholder);
            }
            continue;
        }
        if let Some(placeholder) = placeholders.get(&token) {
            substituted.push((text.len(), token.text().len(), placeholder.clone()));
        }
        text.push_str(token.text());
    }
    let substituted = SubstitutedText {
        text,
        placeholders: substituted,
        first_shift,
    };
    let around = ("fn __apfmt() { match () ", " }");
    reparse(tree, &substituted, around, edition, |file| {
        file.syntax()
            .descendants()
            .find_map(ast::MatchArmList::cast)
    })
}

/// The ranges of the predicates but `_`, each with its tokens separated by spaces and without
/// trailing commas; `None` if it is not a list of arms, or with a comment in a predicate
fn cfg_arm_predicates(
    tree: &ast::TokenTree,
    edition: Edition,
    placeholders: &Placeholders,
) -> Option<Vec<(TextRange, String)>> {
    let elements: Vec<_> = (tree.syntax().children_with_tokens())
        .filter(|e| is_code_kind(e.kind()))
        .collect();
    let mut rest = &elements[1..elements.len() - 1];
    let mut predicates = Vec::new();
    while !rest.is_empty() {
        let arrow = rest
            .windows(2)
            .position(|w| w[0].kind() == T![=] && w[1].kind() == T![>])?;
        let (first, last) = (rest[..arrow].first()?, rest[..arrow].last()?);
        if arrow > 1 || first.kind() != T![_] {
            let range = TextRange::new(first.text_range().start(), last.text_range().end());
            let text = cfg_predicate_text(tree, range, placeholders)?;
            parse_cfg_predicate(&text, edition)?;
            predicates.push((range, text));
        }
        rest = &rest[arrow + 2..];
        let is_block = rest
            .first()?
            .as_node()
            .is_some_and(|node| first_token(node).is_some_and(|t| t.kind() == T!['{']));
        let is_comma = |e: &SyntaxElement| e.kind() == T![,];
        let end = if is_block {
            1 + usize::from(rest.get(1).is_some_and(is_comma))
        } else {
            rest.iter().position(is_comma).map_or(rest.len(), |i| i + 1)
        };
        rest = &rest[end..];
    }
    Some(predicates)
}

fn cfg_predicate_text(
    tree: &ast::TokenTree,
    range: TextRange,
    placeholders: &Placeholders,
) -> Option<String> {
    let mut texts: Vec<&str> = Vec::new();
    let tokens: Vec<_> = (tree.syntax().descendants_with_tokens())
        .filter_map(|e| e.into_token())
        .filter(|t| range.contains_range(t.text_range()) && t.kind() != SyntaxKind::WHITESPACE)
        .collect();
    for token in &tokens {
        if !is_code_kind(token.kind()) {
            return None;
        }
        if token.kind() == T![')'] && texts.last() == Some(&",") {
            texts.pop();
        }
        texts.push(
            placeholders
                .get(token)
                .map_or(token.text(), |p| p.source.as_str()),
        );
    }
    Some(texts.join(" "))
}

/// A predicate of `#[cfg(...)]`
pub(crate) fn parse_cfg_predicate(text: &str, edition: Edition) -> Option<ast::CfgPredicate> {
    let file = SourceFile::parse(&format!("#[cfg({text})] struct S;"), edition);
    if !file.errors().is_empty() {
        return None;
    }
    let root = file.tree();
    let predicate = (root.syntax().descendants()).find_map(ast::CfgPredicate::cast)?;
    (predicate.syntax().text() == text).then_some(predicate)
}

/// Of a repetition, a statement or an item, which may not stand for an expression
const STATEMENTS_PLACEHOLDER: &str = "__apfmt_statements";

/// A metavariable that may not stand for an expression (`Placeholder::may_be_statement`)
pub(crate) fn may_be_statement(expr: &ast::Expr, placeholders: &Placeholders) -> bool {
    let first = first_token(expr.syntax());
    first == last_token(expr.syntax())
        && first.is_some_and(|token| placeholders.get(&token).is_some_and(|p| p.may_be_statement))
}

struct SubstitutedText {
    text: String,
    /// The offset and length of each placeholder in `text`, with the text it stands for
    placeholders: Vec<(usize, usize, Placeholder)>,
    /// The offset of the first placeholder whose length differs from the source it replaces
    first_shift: Option<usize>,
}

/// The text of `tree`; with `specifiers` (a `macro_rules!` transcriber), `$name` is replaced by a
/// token valid for its fragment, a single-line repetition by `STATEMENTS_PLACEHOLDER`
fn substituted_text(
    tree: &ast::TokenTree,
    specifiers: Option<&FxHashMap<String, String>>,
    placeholders: &Placeholders,
) -> Option<SubstitutedText> {
    let mut text = String::new();
    let mut substituted = Vec::new();
    let mut first_shift = None;
    let tokens: Vec<_> = (tree.syntax().descendants_with_tokens())
        .filter_map(|e| e.into_token())
        .collect();
    let mut i = 0;
    while let Some(token) = tokens.get(i) {
        i += 1;
        if let Some(specifiers) = specifiers.filter(|_| token.kind() == SyntaxKind::DOLLAR) {
            let next = tokens.get(i)?;
            if next.kind() == T!['('] {
                let end = repetition_end(&tokens, i)?;
                let source: String = tokens[i - 1..=end].iter().map(|t| t.text()).collect();
                if source.contains('\n') {
                    return None;
                }
                let placeholder = STATEMENTS_PLACEHOLDER;
                if source.len() != placeholder.len() {
                    first_shift.get_or_insert(text.len());
                }
                let source = Placeholder {
                    source,
                    may_be_statement: true,
                };
                substituted.push((text.len(), placeholder.len(), source));
                text.push_str(placeholder);
                i = end + 1;
                continue;
            }
            let name = Some(next).filter(|n| n.kind().is_any_identifier())?;
            i += 1;
            let specifier = specifiers.get(name.text()).map(String::as_str);
            let placeholder = match specifier {
                Some("lifetime") => format!("'{}", name.text()),
                Some("vis") => "pub".to_string(),
                Some("stmt" | "item") => STATEMENTS_PLACEHOLDER.to_string(),
                _ => format!("_{}", name.text()),
            };
            let source = format!("${}", name.text());
            if source.len() != placeholder.len() {
                first_shift.get_or_insert(text.len());
            }
            let source = Placeholder {
                source,
                may_be_statement: matches!(specifier, None | Some("stmt" | "item" | "tt")),
            };
            substituted.push((text.len(), placeholder.len(), source));
            text.push_str(&placeholder);
            continue;
        }
        if let Some(placeholder) = placeholders.get(token) {
            substituted.push((text.len(), token.text().len(), placeholder.clone()));
        }
        text.push_str(token.text());
    }
    Some(SubstitutedText {
        text,
        placeholders: substituted,
        first_shift,
    })
}

/// The index of the operator `*`, `+` or `?` of the repetition whose `(` is at `open`
fn repetition_end(tokens: &[SyntaxToken], open: usize) -> Option<usize> {
    let group = tokens[open].parent()?;
    let is_close = |t: &SyntaxToken| t.kind() == T![')'] && t.parent().as_ref() == Some(&group);
    let close = open + tokens[open..].iter().position(is_close)?;
    let is_op = |t: &SyntaxToken| matches!(t.kind(), T![*] | T![+] | T![?]);
    let after = |i: usize| (i..tokens.len()).find(|&i| is_code_kind(tokens[i].kind()));
    let first = after(close + 1)?;
    if is_op(&tokens[first]) {
        return Some(first);
    }
    let op = after(first + 1)?;
    is_op(&tokens[op]).then_some(op)
}

/// Whether formatting could join or split adjacent punctuation, which a procedural macro may read
/// as one operator (`& &x` → `&&x`); commas, semicolons, `?` and `_` may change
fn changes_punct_spacing(node: &SyntaxNode) -> bool {
    // A nested token tree is checked when it is parsed itself
    let is_punct = |t: &SyntaxToken| {
        t.kind().is_punct()
            && t.parent()
                .is_none_or(|p| p.kind() != SyntaxKind::TOKEN_TREE)
            && !matches!(
                t.kind(),
                T!['('] | T![')'] | T!['['] | T![']'] | T!['{'] | T!['}'] | T![,] | T![;] | T![_]
            )
    };
    let tokens = node
        .descendants_with_tokens()
        .filter_map(|e| e.into_token());
    tokens
        .filter(|t| is_punct(t) && t.kind() != T![?])
        .any(|first| {
            let Some(next) = next_token(&first) else {
                return false;
            };
            let joined = next.kind() != SyntaxKind::WHITESPACE;
            let second = if joined {
                Some(next)
            } else {
                next_token(&next)
            };
            second.is_some_and(|second| {
                is_punct(&second)
                    && node.text_range().contains_range(second.text_range())
                    && joined != is_printed_joined(&first, &second)
            })
        })
}

/// Whether apfmt prints `first` and `second` without whitespace between them: prefix operators, ref
/// patterns, ranges, paths, and angle brackets (`!!x`, `|&x|`, `..=-1`, `a::*`, `>>`)
fn is_printed_joined(first: &SyntaxToken, second: &SyntaxToken) -> bool {
    use SyntaxKind::{PARAM_LIST, PREFIX_EXPR, PTR_TYPE, REF_EXPR, REF_PAT, REF_TYPE};
    let parent = first.parent();
    let opens_parent = || parent.as_ref().and_then(first_token).as_ref() == Some(first);
    match (first.kind(), parent.as_ref().map(|p| p.kind())) {
        (_, Some(PREFIX_EXPR | REF_EXPR | REF_PAT | REF_TYPE | PTR_TYPE))
        | (T![|], Some(PARAM_LIST)) => opens_parent(),
        (T![..] | T![..=] | T![...], Some(SyntaxKind::RANGE_EXPR | SyntaxKind::RANGE_PAT)) => true,
        (T![::], _) => matches!(second.kind(), T![<] | T![*]),
        (T![<], Some(kind)) => kind == SyntaxKind::GENERIC_PARAM_LIST || is_angle_list(kind),
        (T![>], Some(kind)) => {
            is_angle_list(kind)
                && matches!(
                    second.kind(),
                    T![>] | T![::] | T![|] | T![:] | T![.] | T![?] | T![!]
                )
        }
        _ => false,
    }
}

/// `<` and `>` as angle brackets (`Vec<T>`), not comparisons; item generic parameters are followed
/// by a space (`impl<T> ::a::B`)
fn is_angle_list(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::GENERIC_ARG_LIST | SyntaxKind::TYPE_ANCHOR | SyntaxKind::PATH_SEGMENT
    )
}

/// `a < b > c`, `a == b == c`: rust-analyzer parses it, rustc rejects it
fn has_chained_comparison(node: &SyntaxNode) -> bool {
    let is_comparison =
        |expr: &ast::BinExpr| matches!(expr.op_kind(), Some(ast::BinaryOp::CmpOp(_)));
    node.descendants()
        .filter_map(ast::BinExpr::cast)
        .filter(is_comparison)
        .any(|expr| {
            (expr.lhs().into_iter().chain(expr.rhs())).any(|operand| match operand {
                ast::Expr::BinExpr(operand) => is_comparison(&operand),
                _ => false,
            })
        })
}

/// Errors rust-analyzer parses without reporting them, rustc rejects them: an array without a
/// length (`[x;]`), a prefix expression without an operand (`Box<->`), or a stray token in a bound
/// list (`T: const`)
pub(crate) fn unreported_syntax_errors(node: &SyntaxNode) -> impl Iterator<Item = SyntaxError> {
    node.descendants().filter_map(|node| match node.kind() {
        SyntaxKind::ARRAY_EXPR => {
            let array = ast::ArrayExpr::cast(node)?;
            let bracket = array.r_brack_token()?;
            (array.semicolon_token().is_some() && array.exprs().count() < 2).then(|| {
                SyntaxError::new_at_offset("expected expression", bracket.text_range().start())
            })
        }
        SyntaxKind::PREFIX_EXPR => {
            let prefix = ast::PrefixExpr::cast(node)?;
            prefix.expr().is_none().then(|| {
                SyntaxError::new_at_offset(
                    "expected expression",
                    prefix.syntax().text_range().end(),
                )
            })
        }
        SyntaxKind::TYPE_BOUND_LIST => {
            let token = (node.children_with_tokens())
                .filter_map(|e| e.into_token())
                .find(|t| is_code_kind(t.kind()) && t.kind() != T![+])?;
            Some(SyntaxError::new_at_offset(
                "expected a bound",
                token.text_range().end(),
            ))
        }
        _ => None,
    })
}

/// `substituted` parsed between `prefix` and `suffix` as the node `pick` finds; `None` on syntax
/// errors, punctuation spacing changes, or if the node is not exactly the text.
fn reparse<N: AstNode>(
    tree: &ast::TokenTree,
    substituted: &SubstitutedText,
    (prefix, suffix): (&str, &str),
    edition: Edition,
    pick: impl FnOnce(SourceFile) -> Option<N>,
) -> Option<Reparsed<N>> {
    let text = &substituted.text;
    let prefix = format!("{}{prefix}", line_indentation(&first_token(tree.syntax())?));
    let file = SourceFile::parse(&format!("{prefix}{text}{suffix}"), edition);
    let root = file.tree().syntax().clone();
    if !file.errors().is_empty()
        || has_chained_comparison(&root)
        || unreported_syntax_errors(&root).next().is_some()
    {
        return None;
    }
    let node = pick(file.tree())?;
    if node.syntax().text() != text.as_str() || changes_punct_spacing(node.syntax()) {
        return None;
    }
    let placeholders = (substituted.placeholders.iter())
        .map(|(offset, len, source)| {
            let start = TextSize::from((prefix.len() + offset) as u32);
            let token = root.token_at_offset(start).right_biased()?;
            // Not merged with a neighbour: `$a$b` would be the identifier `_a_b`
            let range = token.text_range();
            (range.start() == start && range.len() == TextSize::from(*len as u32))
                .then(|| (token, source.clone()))
        })
        .collect::<Option<Vec<_>>>()?;
    let origin = ReparseOrigin {
        source: tree.syntax().text_range(),
        start: TextSize::from(prefix.len() as u32),
        exact_len: TextSize::from(substituted.first_shift.unwrap_or(text.len()) as u32),
    };
    Some(Reparsed {
        node,
        placeholders,
        origin,
    })
}

/// The token tree parsed as `N` (`(...)` as call arguments, `[...]` as an array); `None` if it does
/// not parse as exactly that node
pub(crate) fn parse_token_tree<N: AstNode>(
    tree: &ast::TokenTree,
    edition: Edition,
    placeholders: &Placeholders,
) -> Option<Reparsed<N>> {
    let substituted = substituted_text(tree, None, placeholders)?;
    let prefix = if tree.l_paren_token().is_some() {
        "const _: () = __apfmt"
    } else {
        "const _: () = "
    };
    reparse(tree, &substituted, (prefix, ";"), edition, |file| {
        let Some(ast::Item::Const(item)) = file.items().next() else {
            return None;
        };
        item.body()?.syntax().descendants().find_map(N::cast)
    })
}

/// The transcriber of `rule` parsed as items, else as a function body, with placeholders for its
/// metavariables; `None` for `()`/`[]`, a repetition, or if it does not parse
pub(crate) fn parse_transcriber(
    rule: &MacroRule,
    edition: Edition,
    placeholders: &Placeholders,
) -> Option<Reparsed<SyntaxNode>> {
    let tree = &rule.transcriber;
    tree.l_curly_token()?;
    let specifiers = fragment_specifiers(&rule.matcher);
    let substituted = substituted_text(tree, Some(&specifiers), placeholders)?;
    let items = reparse(
        tree,
        &substituted,
        ("mod __apfmt ", ""),
        edition,
        |file| match file.items().next()? {
            ast::Item::Module(item) => item.item_list(),
            _ => None,
        },
    );
    let body = || {
        reparse(
            tree,
            &substituted,
            ("fn __apfmt() ", ""),
            edition,
            |file| match file.items().next()? {
                ast::Item::Fn(item) => item.body(),
                _ => None,
            },
        )
    };
    (items.map(Reparsed::into_syntax)).or_else(|| body().map(Reparsed::into_syntax))
}

/// `(matcher) => { transcriber }`; `=>` is two tokens in a token tree
pub(crate) struct MacroRule {
    pub matcher: ast::TokenTree,
    pub arrow: (SyntaxToken, SyntaxToken),
    pub transcriber: ast::TokenTree,
}

/// Separated by `;`; `None` when the token tree is not such a list
pub(crate) fn macro_rules_rules(tree: &ast::TokenTree) -> Option<Vec<MacroRule>> {
    tree.l_curly_token()?;
    let mut elements = (tree.syntax().children_with_tokens())
        .filter(|e| is_code_kind(e.kind()))
        .skip(1);
    let mut rules = Vec::new();
    loop {
        let matcher = match elements.next()? {
            NodeOrToken::Node(node) => ast::TokenTree::cast(node)?,
            NodeOrToken::Token(token) if token.kind() == SyntaxKind::R_CURLY => return Some(rules),
            NodeOrToken::Token(_) => return None,
        };
        let eq = elements.next()?.into_token()?;
        let gt = elements.next()?.into_token()?;
        if eq.kind() != SyntaxKind::EQ
            || next_token(&eq).as_ref() != Some(&gt)
            || gt.kind() != SyntaxKind::R_ANGLE
        {
            return None;
        }
        let transcriber = ast::TokenTree::cast(elements.next()?.into_node()?)?;
        rules.push(MacroRule {
            matcher,
            arrow: (eq, gt),
            transcriber,
        });
        match elements.next()?.kind() {
            SyntaxKind::SEMICOLON => {}
            SyntaxKind::R_CURLY => return Some(rules),
            _ => return None,
        }
    }
}

/// `x` → `expr` for `$x:expr`
fn fragment_specifiers(matcher: &ast::TokenTree) -> FxHashMap<String, String> {
    let tokens: Vec<_> = (matcher.syntax().descendants_with_tokens())
        .filter_map(|e| e.into_token())
        .filter(|t| is_code_kind(t.kind()))
        .collect();
    tokens
        .windows(4)
        .filter(|w| w[0].kind() == SyntaxKind::DOLLAR && w[2].kind() == SyntaxKind::COLON)
        .map(|w| (w[1].text().to_string(), w[3].text().to_string()))
        .collect()
}

/// Both from 1, the column in characters
pub(crate) fn line_column(code: &str, offset: TextSize) -> (usize, usize) {
    LineColumns::new(code).at(offset)
}

/// `line_column` of ascending offsets, each scanning only the text after the previous one
pub(crate) struct LineColumns<'a> {
    code: &'a str,
    scanned: usize,
    line: usize,
    line_start: usize,
}

impl<'a> LineColumns<'a> {
    pub fn new(code: &'a str) -> Self {
        LineColumns {
            code,
            scanned: 0,
            line: 1,
            line_start: 0,
        }
    }

    pub fn at(&mut self, offset: TextSize) -> (usize, usize) {
        let offset = usize::from(offset).min(self.code.len());
        let text = &self.code[self.scanned..offset];
        self.line += text.matches('\n').count();
        if let Some(i) = text.rfind('\n') {
            self.line_start = self.scanned + i + 1;
        }
        self.scanned = offset;
        (
            self.line,
            self.code[self.line_start..offset].chars().count() + 1,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_columns_of_ascending_offsets() {
        let code = "aé\n\nbc\nd";
        let mut line_columns = LineColumns::new(code);
        // Repeated, then in the same line, then lines further, the last past the end
        for (offset, expected) in [
            (0, (1, 1)),
            (0, (1, 1)),
            (3, (1, 3)),
            (4, (2, 1)),
            (5, (3, 1)),
            (6, (3, 2)),
            (8, (4, 1)),
            (100, (4, 2)),
        ] {
            let offset = TextSize::new(offset);
            assert_eq!(line_columns.at(offset), expected, "{offset:?}");
            assert_eq!(line_column(code, offset), expected, "{offset:?}");
        }
    }
}
