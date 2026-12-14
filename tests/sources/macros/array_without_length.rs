macro_rules! m {
    () => {
        [1;]
    };
}

fn main() {
    m!([x;]);
    m!([[];], 1);
    m![x;];
}
