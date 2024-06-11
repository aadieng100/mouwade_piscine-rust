pub fn transform_and_save_on_heap(s: String) -> Box<Vec<u32>> {
    let transform = |nbr_str: String| -> u32 {
        match nbr_str.strip_suffix("k") {
            Some(e) => {
                let b: f64 = e.parse().expect("I don't Know");
                (b * 1000.0) as u32
            }
            None => nbr_str.parse().expect("Not a number"),
        }
    };
    let tab_final: Vec<_> = s.split_whitespace().map(|n| transform(n.to_string())).collect();
    Box::new(tab_final)
}

pub fn take_value_ownership(a: Box<Vec<u32>>) ->Vec<u32>{
    *a
}
