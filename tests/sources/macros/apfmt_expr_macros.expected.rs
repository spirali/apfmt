// `expr_macros` adds macros whose arguments are expressions to the known ones: the lists nested in
// their arguments get a trailing comma when broken and none on one line, as outside macros. The
// commas of the macro's own arguments and those of other macros are kept as in the source.
fn f() {
    my_assert!(x, Foo(a), [b, c]);
    my_assert!(
        x,
        f(
            aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
            bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
            ccccccccccccccc,
        )
    );
    my_assert!(a, b,);
    other!(x, Foo(a,), [b, c,]);
    path::my_assert!(x, Foo(a));
    dbg!(Foo(a), [b, c]);
    bail!("{}", f(a));
    anyhow::anyhow!("{}", f(a));
    ensure!(x == Foo(a,), "{}", f(b,));
}
