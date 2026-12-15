trait Trait {}
trait Trait2
where
    Self: Sized,
{}
trait Trait3 /* c */ {}
fn f<'a, T, U = u8>() {}
fn g<T>()
where
    T:,
{}
trait X {
    type A;
}
type B = u8;
