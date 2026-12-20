fn main() {
    match 0 {
        _ => {
            { // <-- double braces
                #![allow(unused_variables)]
            }
        }
    }
    match 0 {
        _ => {
            {
                #![allow(unused_variables)]
                1
            }
        }
    }
    let f = || {
        {
            #![allow(unused_variables)]
            1
        }
    };
    let g = || 1;
}
