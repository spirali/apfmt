fn f() {
    let /* a */ &x = /* b */ &y;
    g(/* c */ &z, /* d */ [1]);
    g(/* c */ -z, /* d */ (1, 2), /* e */ !a);
    // Attached to the code in front of the comment
    a /* a */[1];
    a /* a */(1);
    a /* a */::b;
    {}
    /* a */ (x, y) = z;
    x as /* a */ &u8;
    return /* e */ &z;
}

fn g(x /* c */: /* d */ &u8, y: u8 /* e */) {}
type B<'a> = &'a mut /* h */ [u8];
type C = Vec</* a */ &u8>;
