# Changelog

## Unreleased

### Changed

- The `:` of an empty bound list is removed (`trait A: {}` → `trait A {}`, `fn f<'a:, T:>()` → `fn f<'a, T>()`, `type A: = u8;` → `type A = u8;`), as in rustfmt. `where T:` keeps it.
- A broken operator chain after `=` moves to the next line instead of breaking an operand other than the last (`let x = a` / `    .b()` / `    && c` → `let x =` / `    a.b()` / `        && c`).

### Added

- The option `fn_single_line` (default `false`).
- The option `brace_style` (default `"SameLineWhere"`).

### Fixed

- An array without a length (`[x;]`) no longer causes a panic: it is reported as a syntax error, and copied unchanged in a macro.
- An unnamed enum variant no longer causes a panic.
- An empty bound list after a trait or an associated type (`trait A: {}`, `type A:;`) no longer causes a panic.
- Unsupported syntax in the arguments of a macro call (`println!(#[cfg(false)] "")`) no longer causes a panic, and is reported at its position in the file.
- Attributes on generic parameters (`fn f<#[cfg(x)] T>`, `for<#[cfg(x)] 'a>`) are no longer dropped.
- The blank line after an empty bound before `;` (`where u8:;`) is no longer dropped.
- In `macro_rules!`, the braces around a token tree or an undeclared metavariable (`{ $t }` with `$t:tt`) are no longer removed from match arms and closure bodies: `$t` may be `;`, and the macro would no longer compile.
- The comma of a `cfg_attr` with no attributes (`#[cfg_attr(FALSE,)]`) is no longer removed
- Default values for struct fields (unstable feature `default_field_values`) are no longer dropped
- Adjacent dots are no longer merged into other tokens: `1. ..` and `.. ..` keep their space, and `0. .f()` becomes `(0.).f()`, as in rustfmt
- A method call on a closure returning a range without an end (`|| 1.. .f()`, `|| .. .f()`) no longer becomes `|| 1...f()`, which broke the code: it becomes `(|| 1..).f()`, as in rustfmt
- A `matches!` pattern with a leading `|` is no longer formatted as a closure (which broke the code); the call is copied unchanged
- Frontmatter (`---` ... `---`) and the comments after it are no longer dropped
- The `where` clause of a generic `const` is no longer dropped
- A closure body starting with a block-like expression (`|a| { f }(a)`) no longer gets added braces, which broke the code
- An associated type bound with an empty bound list (`Iterator<Item: >`) no longer causes a panic
- A stray token in a bound list (`type A: const;`) no longer causes a panic or is dropped: it is reported as a syntax error
- An attribute on the `..` of a struct pattern (`S { #[cfg(x)] .. }`) is no longer dropped
- `unsafe` and `mut(...)` of a field (unstable: `unsafe a: u8`, `pub mut(crate) a: u8`) are no longer dropped
- `super` of `super let` (unstable) is no longer dropped
- The qualifiers of an `extern` block other than `unsafe` (`pub extern "C" {}`) and an attribute on the `..` of a struct literal are no longer dropped
- The space after `impl` or `impl<T>` is no longer dropped in front of a type starting with a symbol: `impl<T> *const T {}` instead of `impl<T>*const T {}`
- The space between a block comment and an operand starting with a symbol is no longer dropped: `= /* a */ &x` instead of `= /* a */&x`
- Comments inside `[const]` of a trait bound are spaced as in other brackets: `[/* c */ const] A` instead of `[ /* c */const] A`

## 0.2.0 (2026-12-14)

### Changed

- `;` is added after the last expression of a loop body (`for x in xs { g(x) }` → `g(x);`), as in rustfmt's style edition 2027. 
- The arms of `cfg_select! { ... }` are formatted like those of a `match`. Before, the call was copied unchanged.

### Added

- The option `reorder_modules` (default `true`), also read from `rustfmt.toml`.

### Fixed

- In `macro_rules!`, the braces around a repetition, a statement or an item (`{ $($body)* }`, `{ $s }`) are no longer removed from match arms and closure bodies, which could break the macro.

## 0.1.0 (2026-11-14)

Initial release.
