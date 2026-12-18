// An associated type bound ending with an empty bound list, after a type with an empty bound list
struct Flatten<I>
where
    Iterator<Item: >:, {}

fn f<T: Iterator<Item:>>() {}
