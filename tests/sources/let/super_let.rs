#![feature(super_let)]
pub const C: &i32 = {
    super let x = 1;
    &x
};

fn f() {
    #[a]
    super   let mut  y: Vec<u8> = Vec::new();
    super let z;
    super let Some(w) = g() else { return };
    super let aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa = bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb(ccccccc);
}
