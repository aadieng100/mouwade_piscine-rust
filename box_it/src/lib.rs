pub fn transform_and_save_on_heap(s: String) -> Box<Vec<u32>> {
    let mut res = Vec::new();
    let s_split = s.split_whitespace();
    for i in s_split {
        if i.ends_with("k") {
            let new_i = i.replace("k", "");
            let nbr = new_i.parse::<f32>().unwrap();
            res.push((nbr * 1000.0) as u32);
        } else {
            let nbr = i.parse::<f32>().unwrap();
            res.push(nbr as u32);
        }
    }
    Box::new(res)
}
pub fn take_value_ownership(a: Box<Vec<u32>>) -> Vec<u32> {
    *a
}