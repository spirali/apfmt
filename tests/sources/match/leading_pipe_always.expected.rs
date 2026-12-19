fn scope() {
    match x {
        /*a*/
        | -1 => {}
        | 0 | 1 | 2 => {}
        /*b*/ | 3 | 4 => {}
        /*c*/ | /*d*/ 5 => {}
        | //
            _ => {}
    }

    match setting {
        | Setting::First
        | Setting::Second
        | Setting::Third
        | Setting::Fourth
        | Setting::Fifth
        | Setting::Sixth => {}
    }
}
