pub(crate) mod cargo;
pub(crate) mod lookup;
pub(crate) mod parser;
pub(crate) mod source;

use ra_ap_syntax::Edition;

/// The line endings of the output (rustfmt's `newline_style`)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewlineStyle {
    /// Those of the first line of the source (as rustfmt documents it; rustfmt itself always writes
    /// `\n`)
    Auto,
    /// `\r\n` on Windows, `\n` elsewhere
    Native,
    /// `\n`
    Unix,
    /// `\r\n`
    Windows,
}

impl NewlineStyle {
    pub fn uses_crlf(self, source: &str) -> bool {
        match self {
            NewlineStyle::Auto => source
                .find('\n')
                .is_some_and(|i| source[..i].ends_with('\r')),
            NewlineStyle::Native => cfg!(windows),
            NewlineStyle::Unix => false,
            NewlineStyle::Windows => true,
        }
    }
}

/// Where the `{` of an item body goes (rustfmt's `brace_style`)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BraceStyle {
    /// On its own line, unless the body is on the line of `{` (`struct A {}`)
    AlwaysNextLine,
    /// On the last line of the head, also after a broken head or a `where` clause (`T: Copy, {`)
    PreferSameLine,
    /// On its own line after a broken head or a `where` clause (Style Guide)
    SameLineWhere,
}

#[derive(Clone, Copy, Debug)]
pub enum MatchArmLeadingPipes {
    Never,
    Always,
    Preserve,
}

pub struct Config {
    pub max_width: u32,
    pub tab_spaces: u32,
    pub blank_lines_upper_bound: u32,
    pub fn_call_width: u32,
    /// Maximal width of a chain of fields and method calls put on a single line: `a.b().c()`
    pub chain_width: u32,
    /// Maximal width of the elements of an array literal put on a single line
    pub array_width: u32,
    /// Maximal width of the fields of a struct literal or pattern put on a single line: `S { a, b
    /// }`
    pub struct_lit_width: u32,
    /// Maximal width of the arguments of a function-like attribute put on a single line:
    /// `#[derive(A, B)]`
    pub attr_fn_like_width: u32,
    /// Maximal width of the fields of an enum struct variant put on a single line: `A { x: u32 }`
    pub struct_variant_width: u32,
    /// Maximal width of `if a { b } else { c }` put on a single line
    pub single_line_if_else_max_width: u32,
    /// Maximal width of `let pat = init else { expr };` put on a single line; 0 always breaks it
    pub single_line_let_else_max_width: u32,
    /// Maximal width of a simple argument for which a broken call is filled on lines (`a, b, c,` /
    /// `d, e,`) instead of one per line; 0 disables it
    pub short_array_element_width_threshold: u32,
    /// `;` after a `return`, `break` or `continue` ending a broken block (`break;`), or none
    /// (`break`); since edition 2024 also after another expression ending a loop body
    pub trailing_semicolon: bool,
    /// `,` after a match arm whose body is a block (`A => {` / `...` / `},`); the Style Guide puts none
    pub match_block_trailing_comma: bool,
    pub match_arm_leading_pipes: MatchArmLeadingPipes,
    /// `fn f() -> T { expr }` on a single line when its body holds a single statement or expression
    pub fn_single_line: bool,
    pub brace_style: BraceStyle,
    /// Sorts groups of `mod name;`
    pub reorder_modules: bool,
    /// Formats the transcribers of `macro_rules!` that parse (rustfmt's `format_macro_bodies`)
    pub format_macro_bodies: bool,
    /// The gap after which the widest list items do not align their trailing comments; 0 disables it
    pub trailing_comment_align_threshold: u32,
    /// The cost of an overflowing line, in columns of overflow
    pub overflow_line_penalty: u32,
    /// `//a` -> `// a`, `/*a*/` -> `/* a */`; off by default, as rustfmt leaves comments alone
    pub normalize_comment_sigil_spacing: bool,
    /// Macros taking expressions, besides the known ones: the trailing commas of the lists in their
    /// arguments are normalized
    pub expr_macros: Vec<String>,
    pub newline_style: NewlineStyle,
    pub edition: Edition,
    /// rustfmt's `disable_all_formatting`; the caller outputs the source unchanged
    pub disable_all_formatting: bool,
    pub dump_parse_tree: bool,
    pub dump_doc_tree: bool,
    pub check_result: bool,
    /// Copies the syntax apfmt cannot format yet unchanged and reports it in
    /// `Formatted::unsupported`; otherwise formatting fails with `Error::Unsupported`
    pub allow_unsupported: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            max_width: 100,
            tab_spaces: 4,
            blank_lines_upper_bound: 1,
            fn_call_width: 60,
            chain_width: 60,
            array_width: 60,
            struct_lit_width: 18,
            attr_fn_like_width: 70,
            struct_variant_width: 35,
            single_line_if_else_max_width: 50,
            single_line_let_else_max_width: 50,
            short_array_element_width_threshold: 10,
            trailing_semicolon: true,
            match_block_trailing_comma: false,
            match_arm_leading_pipes: MatchArmLeadingPipes::Never,
            fn_single_line: false,
            brace_style: BraceStyle::SameLineWhere,
            reorder_modules: true,
            format_macro_bodies: true,
            trailing_comment_align_threshold: 40,
            overflow_line_penalty: 20,
            normalize_comment_sigil_spacing: false,
            expr_macros: Vec::new(),
            newline_style: NewlineStyle::Auto,
            edition: Edition::CURRENT,
            disable_all_formatting: false,
            dump_parse_tree: false,
            dump_doc_tree: false,
            check_result: false,
            allow_unsupported: false,
        }
    }
}
