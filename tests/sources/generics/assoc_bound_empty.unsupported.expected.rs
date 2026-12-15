#![feature(return_type_notation)]

trait C {
    fn d(&self) -> impl C<d(..):>;
}
