#![allow(incomplete_features)]
#![feature(unnamed_enum_variants)]

#[repr(u8)]
enum Foo {
    _ = 1,
    A   =   2,
    /// Reserved
    #[cfg(a)]
    _   =   3, // c
    _=4
}

enum Bar {
    _,
    _( u8,u16 ),
    B,
}
