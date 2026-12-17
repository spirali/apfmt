#[cfg_attr(FALSE,)] //~ ERROR `#[cfg_attr]` does not expand to any attributes
fn _f() {}

#[cfg_attr(not(FALSE),)]
fn _g() {}

#[cfg_attr(not(FALSE), derive(Debug))]
struct S;

#[cfg_attr(
    all(
        feature = "aaaaaaaaaaaaaaaaaaaaaaaa",
        feature = "bbbbbbbbbbbbbbbbbbbbbbbbbbbb",
        target_os = "linux",
    ),
)]
fn h() {}

fn main() {}
