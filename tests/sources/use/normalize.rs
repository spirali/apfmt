use a::{b};

use a::{b as c};

use a::{b::{c}};

use a::{b::{c, d}};

use a::{self};

use {b};

use a::{c, {}};

use {};

use ::{{}, {}};

use a::{b::{c}, d};

use {x, {}};
fn f() {
    use {};
}

// The path of an empty list is imported (a trait for its methods)
use a::{};

use a::{{}};

use a::{b::{}};

use e::{x, b::{}};
