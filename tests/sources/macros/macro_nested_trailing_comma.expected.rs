// In the arguments of a macro call other than `vec!` and the format-string macros, the lists keep
// the trailing commas of the source, as in rustfmt: the macro may match them literally (`[$a,]`)
macro_rules! zip {
    ([$a:expr, $b:expr, $($rest:expr),*]) => {
        zip!([$($rest),*], $a.zip($b), (x, y), [x, y])
    };

    ([$a:expr], $zip:expr, $pat:pat, [$($flat:expr),*]) => {
        zip!([$a,], $zip, $pat, [$($flat),*])
    };
}

fn main() {
    foo!([a, b,], c);
    foo!(f(a,), b);
    foo!(f(x, [a, b,]), b);
    foo!(x + [a, b,]);
    foo!((a, b,), b);
    foo![[a,], b,];
    foo!(
        f(
            aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
            bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
            ccccccccccccccccccccc
        ),
        b
    );
    foo!(
        f(
            aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
            bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
            ccccccccccccccccccccc,
        ),
        b
    );
    let x = f([a, b], c);
    let x = vec![[a, b], c];
}
