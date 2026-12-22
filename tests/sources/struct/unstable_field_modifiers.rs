struct S {
    pub  mut( crate )  a: u8,
    #[a] unsafe   b: u8,
    pub(crate) mut(in a::b) unsafe c: Vec<u8>,
    mut(self) d: u8 = 1,
}

struct T(pub(crate) mut( super ) i32, mut(self) &'static u8);
