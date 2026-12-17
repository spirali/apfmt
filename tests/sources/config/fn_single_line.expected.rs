// `fn_single_line`: a body holding a single statement or expression, without comments or
// attributes, on the line of the signature when the whole function fits within `max_width`
impl A {
    pub fn node(&self) -> NodeId { self.node }
    fn statement() { foo(); }
    fn let_statement() { let x = 1; }
    fn empty() {}
    fn if_else() -> u32 { if a { 1 } else { 2 } }
    fn unsafe_block() -> u32 { unsafe { 1 } }
    fn closure() -> impl Fn(u32) -> u32 { |x| x + 1 }
    fn tail_macro() -> Vec<u32> { vec![1, 2, 3] }
    // apfmt also puts a macro call statement on the line; rustfmt breaks it
    fn macro_statement() { println!("x"); }
    /// doc
    #[inline]
    fn with_attrs() -> u32 { 1 } // trailing

    // A jump keeps or lacks `;` as written (as rustfmt); `trailing_semicolon` adds it when broken
    fn return_statement() -> u32 { return 5; }
    fn return_tail() -> u32 { return 5 }

    // Broken
    fn two_statements() -> u32 {
        let x = 1;
        x
    }
    fn comment() -> u32 {
        // comment
        1
    }
    fn block_comment() -> u32 {
        /* c */ x
    }
    fn inner_attr() -> u32 {
        #![allow(x)]
        1
    }
    fn stmt_attr() {
        #[cfg(x)]
        foo();
    }
    fn brace_macro() {
        foo! {}
    }
    fn item() {
        fn inner() {}
    }
    fn match_expr() -> u32 {
        match x {
            _ => 1,
        }
    }
    fn where_clause<T>() -> T
    where
        T: Default,
    {
        T::default()
    }
    fn too_long(aaaaaaaaaaaaaaaaaaaaaa: u32, bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb: u32) -> u32 {
        aaaaaaaaaaaaaaaaaaaaaa + 1
    }
    fn broken_params(
        aaaaaaaaaaaaaaaaaaaaaa: u32,
        bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb: u32,
    ) -> u32 {
        a
    }
    fn broken_body() -> u32 {
        f(
            aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
            bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
            cccccc,
        )
    }
}

fn top_level() -> u32 { 1 }
