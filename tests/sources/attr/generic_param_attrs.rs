// https://github.com/rust-lang/rust/issues/139825
struct A
where
    for<#[cfg(b)] c> u8:;

fn f<#[cfg(x)] 'a, #[cfg(y)] T: Clone, #[cfg(z)] const N: usize>() -> u32
where
    for<#[cfg(z)] 'b> T: X<'b>,
{
    1
}

type F = for<#[cfg(b)] 'a> fn(&'a u8);

struct Long<#[cfg(feature = "first_feature")] FirstParameter, #[cfg(feature = "second")] Second>(
    FirstParameter,
    Second,
);

impl<#[may_dangle] T> Drop for B<T> {
    fn drop(&mut self) {}
}
