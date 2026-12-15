fn main() {
    let x = "ö";
    println!(#[cfg(false)] "");
    foo!(a, bar!(#[cfg(false)] "ß"));
}

macro_rules! m {
    ($v:vis) => {
        $v fn f() {
            g("é", #[cfg(false)] 1);
        }
    };
}
