pub fn is_armstrong_number(nb: u32) -> Option<u32> {
    let num_str = nb.to_string();
    let num_digits = num_str.len() as u32;
    let armstrong_sum: u32 = num_str
        .chars()
        .map(|c| c.to_digit(10).unwrap().pow(num_digits))
        .sum();
    if armstrong_sum == nb {
        Some(nb)
    } else {
        None
    }
}
