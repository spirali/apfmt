fn f() {
    let a = S {
        #[a]
        ..b
    };
    let a = S {
        x: 1,
        #[a]
        #[b]
        ..Default::default()
    };
}
