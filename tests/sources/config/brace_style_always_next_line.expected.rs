fn empty() {}
fn body()
{
    x();
}
fn with_where<T>(x: T)
where
    T: Copy,
{
    x();
}
fn long_function_name(
    argument_one: SomeLongType,
    argument_two: SomeLongType,
    argument_three: u32,
) -> u32
{
    x();
}
fn long_return_type(
    argument_one: SomeLongType,
    argument_two: SomeLongType,
) -> Result<SomeLongType, Error>
{
    x();
}
fn comment() // c
{
    x();
}
struct Empty {}
struct Fields
{
    a: u32,
}
struct Generic<T>
where
    T: Copy,
{
    a: T,
}
struct Tuple<T>(T)
where
    T: Copy;
enum Enum
{
    A,
    B,
}
enum GenericEnum<T>
where
    T: Copy,
{
    A(T),
}
trait Empty {}
trait Trait
{
    fn f(&self);
}
pub(crate) unsafe trait LongTraitNameeeeeeeeeeeeeeeeeeeeeeeeeeee:
    Sized + Clone + Copy + Debug + Send + Sync + 'static
{
    fn f();
}
impl S {}
impl S
{
    fn f(&self)
    {
        x();
    }
}
impl<T> Trait for Generic<T>
where
    T: Copy,
{
    fn f(&self) {}
}
impl<T> LongTraitNameeeeeeeeeeeeeeeeeeeeeeeeeeee
    for SomeLongTypeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee<T>
{
    fn f() {}
}
mod empty {}
mod m
{
    #![allow(x)]
    fn f() {}
}
extern "C" {}
extern "C"
{
    fn f();
}
fn main()
{
    let c = || {
        x();
    };
    if a {
        b();
    } else {
        c();
    }
    struct Local
    {
        a: u32,
    }
}
