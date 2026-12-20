// An assignment ending a loop body gets `;` (Style Guide: "Use a semicolon where an expression has
// void type")
fn f() {
    loop {
        x += 1;
    }
    'a: loop {
        h();
        x = match y {
            A => 1,
            B => 2,
        };
    }
    for x in xs {
        a = x; // c
    }
    for x in xs {
        a = x; /* c */
    }
    for x in xs {
        g();
    }
    let c = |x| {
        loop {
            a = x;
        }
    };
    n!(a, |xs| {
        for x in xs {
            a = x;
        }
    });
}
// Other expressions do not (rustfmt's style edition 2027 adds it): the type of a call may be inferred
// from the `()` of the body, `pending::<()>()`
async fn calls() {
    loop {
        std::future::pending().await
    }
    for x in xs {
        g(x)
    }
    while a {
        println!("a")
    }
    for x in xs {
        async { 1 }.await
    }
    for x in xs {
        match x {
            A => y,
        }.g()
    }
}
// Not an expression ending with a block (rustfmt 2027 writes `};` after a plain or `unsafe` one), a
// macro call with braces, or a skipped one
fn blocks() {
    for x in xs {
        unsafe { g(x) }
    }
    for x in xs {
        { g(x) }
    }
    for x in xs {
        if a { g() } else { h() }
    }
    for x in xs {
        match x {
            A => g(),
            B => h(),
        }
    }
    for x in xs {
        for y in ys {
            g(x, y)
        }
    }
    for x in xs {
        m! { a }
    }
    for x in xs {
        #[rustfmt::skip] g( 1 )
    }
}
// Only at the end of the loop body itself, not of the condition
fn others() {
    while {
        g();
        h()
    } {
        i()
    }
    if a {
        g()
    }
    let c = || g();
    h()
}
// A metavariable may be a block or a statement
macro_rules! m {
    ($b:block, $e:expr) => {
        for x in xs {
            $b
        }
        for x in xs {
            a = $e;
        }
    };
}
