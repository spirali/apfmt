fn main() {
    let x = 0.5;
    match x {
        1. .. => println!("{x} >= 1"),
        ..=1. => println!("{x} <= 1"),
        1. ..=2. => println!("between"),
        _ => println!("{x} < 1"),
    }
    let r = 1. ..;
    let r = 1. ..2.;
    let r = 1. ..=2.;
    let r = .. ..;
    let r = .. ..=x;
    let r = x.. ..y;
    .. .. ..;
    let s = 0. .to_string();
    let f = 0. .0;
    let g = 0.?.f();
    let h = 1.0.to_string();
}
