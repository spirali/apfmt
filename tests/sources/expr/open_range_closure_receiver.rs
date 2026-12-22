fn main() {
    let a = || 1.. .method();
    let b = || .. .method();
    let c = || x.. .method();
    let d = move |x| x.. .method().other(2)?.field;
    let e = || .. .. .method();
    let f = || 1. .. .method();
    let g = || || 1.. .method();
    let h = &|| -1.. .method();
    let i = (|| 1..).method();
    let j = (|| { 1.. }).method();
    let k = || (1..).method();
    let l = || 1..=2.method();
    let m = || ..x.method();
    call(|| 1.. .method(), || .. .method());
}
