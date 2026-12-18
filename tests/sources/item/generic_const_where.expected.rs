#![feature(generic_const_items)]
trait Foo {
    const BAR: bool
    where
        Self: Sized;
    const BAZ<T>: usize = 3
    where
        T: Copy;
}

const X<T>: usize = 1
where
    T: Copy;
const Y<T, U>: usize = 1 // one
where
    T: Copy,
    U: Clone;

fn main() {}
