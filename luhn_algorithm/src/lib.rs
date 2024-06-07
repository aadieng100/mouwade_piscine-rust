pub fn is_luhn_formula(code: &str) -> bool {
    let cleaned: String = code.chars().filter(|&c| c != ' ').collect();

    if cleaned.len() <= 1 || !cleaned.chars().all(|c| c.is_digit(10)) {
        return false;
    }

    let mut sum = 0;
    let mut double = false;

    for digit_char in cleaned.chars().rev() {
        let mut digit = digit_char.to_digit(10).unwrap();

        if double {
            digit *= 2;
            if digit > 9 {
                digit -= 9;
            }
        }

        sum += digit;
        double = !double;
    }

    sum % 10 == 0
}
