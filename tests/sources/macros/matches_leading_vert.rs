pub(crate) fn is_whitespace(c: char) -> bool {
    matches!(
        c,
        // End-of-line characters
        | '\u{000A}' // line feed (\n)
        | '\u{000B}' // vertical tab
        | '\u{000C}' // form feed

        // Horizontal space characters
        | '\u{0009}'   // tab (\t)
        | '\u{0020}' // space
    )
}

fn f() {
    assert!(std::matches!(x,   | A | B));
    let y = matches!(x, A | B);
}
