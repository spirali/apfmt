fn f() {
    let S {
        #[cfg(any())]
        ..
    } = x;
    let S {
        a,
        #[cfg(any())]
        ..
    } = x;
    let S {
        a,
        #[a]
        #[b]
        ..
    } = x;
    let S {
        a,
        // c
        #[a] // d
        .. // e
    } = x;
}
