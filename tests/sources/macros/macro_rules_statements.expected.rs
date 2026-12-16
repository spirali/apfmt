// A block with only a repetition, a statement, an item, a token tree or an undeclared metavariable
// keeps its braces: without them, it may not expand to an expression (`;`)
macro_rules! m {
    ($i:item, $s:stmt, $e:expr, $t:tt, $($b:tt)*) => {
        match x {
            A => {
                $($b)*
            }
            B => {
                $s
            }
            C => {
                $i
            }
            D => $e,
            E => {
                $t
            }
            F => {
                $u
            }
        }
        a(|| { $($b)* });
        a(|| { $s });
        a(|| $e);
        a(move || { $t });
        a(|| { $u });
    };
}
