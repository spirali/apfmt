// A body starting with a block-like expression gets no braces: in a block, that expression would
// be a statement of its own
fn main() {
    let a = Some(1u8).map(|a| {
        1 + 2;
        foo
    }(a));
    let b = Some(1u8).map(|a| match a {
        _ => {
            1 + 2;
            foo
        }
    }(a));
    let c = Some(1u8).map(|a| loop {
        break foo;
    }(a));
    let d = Some(1u8).map(|a| { foo }(a)
        .max(3)
        .max(4)
        .max(5)
        .max(6)
        .max(7)
        .max(8)
        .max(9)
        .max(10));
    let e = Some(1u8).map(|a| if true { 1 } else { 2 } + a);
}
