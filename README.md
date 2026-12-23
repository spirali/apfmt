# apfmt

An experimental Rust code formatter. Layouts are chosen by a printer based on the "pretty expressive printer" design.

* `apfmt` follows [Rust Style Guide](https://doc.rust-lang.org/style-guide/) with a few exceptions.
* `apfmt` is quite compatible with `rustfmt`, but 100% compatibility is a non-goal.
  If `apfmt` and `rustfmt` differ:
  - If the `apfmt` output is better, the difference is desired.
  - If both results are equally good and it is cheap to be compatible with rustfmt, it is a bug.
  - If both results are equally good and being compatible is expensive, it will be kept as it is.
  - If the `apfmt` output is worse, it is a bug.
* `apfmt` loads and tries to respect the configuration in `rustfmt.toml`. If `apfmt.toml` exists in a directory, it is loaded and the `rustfmt.toml` in that directory is ignored.

[Blog post introducing apfmt](https://spirali.github.io/blog/apfmt/)

[Differences between apfmt and rustfmt](https://spirali.github.io/apfmt/)


## Usage

```bash
cargo install apfmt            # installs `apfmt` and `cargo-apfmt` from crates.io

cargo apfmt                    # format the package of the current directory, in place
cargo apfmt --check            # write nothing, list the files that would change, exit 1 if any

apfmt file.rs                  # format a file (reads stdin when no file is given)
```

## Configuration

All options can be set in both `rustfmt.toml` and `apfmt.toml`. Options that `apfmt` does not have are ignored in `rustfmt.toml`, but they are an error in `apfmt.toml`.

### Options shared with rustfmt

| Option | Default | Meaning |
|---|---|---|
| `max_width` | `100` | Maximal width of a line |
| `use_small_heuristics` | `"Default"` | How the width limits below (`fn_call_width` to `single_line_let_else_max_width`) are derived from `max_width`: `"Default"` (scaled up when `max_width` is over 100), `"Max"` (all are `max_width`) or `"Off"` |
| `fn_call_width` | `60` | Maximal width of call arguments on a single line |
| `attr_fn_like_width` | `70` | Maximal width of the arguments of a function-like attribute on a single line |
| `struct_lit_width` | `18` | Maximal width of the fields of a struct literal or pattern on a single line |
| `struct_variant_width` | `35` | Maximal width of the fields of an enum struct variant on a single line |
| `array_width` | `60` | Maximal width of array elements on a single line |
| `chain_width` | `60` | Maximal width of a chain of fields and method calls on a single line |
| `single_line_if_else_max_width` | `50` | Maximal width of a single-line `if a { b } else { c }` |
| `single_line_let_else_max_width` | `50` | Maximal width of a single-line `let ... else { ... };`; `0` always breaks it |
| `tab_spaces` | `4` | Number of spaces per indentation level |
| `blank_lines_upper_bound` | `1` | Maximal number of consecutive blank lines |
| `short_array_element_width_threshold` | `10` | Maximal width of simple call arguments and array elements that are filled on lines instead of one per line; `0` disables filling |
| `trailing_semicolon` | `true` | Put `;` after a `return`, `break` or `continue` ending a block |
| `match_block_trailing_comma` | `false` | Put `,` after a match arm whose body is a block |
| `match_arm_leading_pipes` | `"Never"` | Whether patterns in match arms should have a leading pipe `|`: `"Never"`, "`Always`" or `"Preserve"` (only where they're already present in the source) |
| `fn_single_line` | `false` | Put a function whose body is a single statement or expression on a single line: `fn f() -> u32 { 1 }` |
| `brace_style` | `"SameLineWhere"` | Where the `{` of an item body (function, struct, enum, trait, impl, module, extern block) goes: `"SameLineWhere"` (on its own line after a `where` clause or a broken head), `"AlwaysNextLine"` (always on its own line, unless the body is empty) or `"PreferSameLine"` (always on the last line of the head) |
| `newline_style` | `"Auto"` | Line endings: `"Auto"` (as the first line of the source), `"Native"`, `"Unix"` or `"Windows"` |
| `reorder_modules` | `true` | Sort groups of `mod name;` |
| `format_macro_bodies` | `true` | Format the bodies of `macro_rules!` |
| `edition` | `"2024"` | Rust edition; `--edition` and the edition in `Cargo.toml` take precedence |
| `disable_all_formatting` | `false` | Leave the source unchanged |


### Options specific to apfmt

| Option | Default | Meaning |
|---|---|---|
| `trailing_comment_align_threshold` | `40` | Trailing comments of list items are aligned, except after a few widest items separated from the others by a gap of more than this number of columns; `0` disables the alignment |
| `overflow_line_penalty` | `20` | Cost of a line exceeding `max_width`, in columns of overflow |
| `normalize_comment_sigil_spacing` | `false` | Put a space after the opening of a comment: `//a` → `// a`, `/*a*/` → `/* a */` |
| `expr_macros` | `[]` | Names of macros whose arguments are expressions, added to the known ones (`vec`, `dbg`, the format-string macros such as `assert_eq` or `println`, `anyhow`, `bail`, `format_err`): the lists nested in their arguments get a trailing comma when broken and none on one line. In other macros these commas are kept as in the source, since the macro may match them. A name matches the last segment of the macro path |

## License

MIT OR Apache-2.0.
