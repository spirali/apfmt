#![feature(default_field_values)]

struct Struct {
    field: Type = VALUE,
}

// If the expression is too long, we'll break after the `=` instead of let's say the `:`.
struct S {
    pub description: &'static str =
        "loooooooooooooooooooooooooooooooooooooooooooooooooooooooooooong",
    pub callback: Option<fn(u32) -> u32> =
        Some(some_function_with_long_name(argument_one, argument_two)),
}

struct T {
    a: u32 = { 1 + 2 }, // trailing
    b: u32 /* foo */ = /* bar */ 1,
}
