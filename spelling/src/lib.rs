pub fn spell(n: u64) -> String {
    if n == 0 {
        return "zero".to_string();
    }
    let mut result = String::new();
    // Define arrays for spelling numbers
    let ones = ["", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];
    let teens = ["ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"];
    let tens = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    // Function to spell out a number less than 1000
    fn spell_less_than_thousand(n: u64, ones: &[&str], teens: &[&str], tens: &[&str]) -> String {
        let mut result = String::new();
        let hundreds = n / 100;
        let remainder = n % 100;
        if hundreds > 0 {
            result.push_str(ones[hundreds as usize]);
            result.push_str(" hundred");
            if remainder > 0 {
                result.push_str(" ");
            }
        }
        if remainder == 0 {
            // No remainder, so just return the spelled out hundreds
            return result;
        }
        if remainder < 10 {
            result.push_str(ones[remainder as usize]);
        } else if remainder < 20 {
            result.push_str(teens[(remainder - 10) as usize]);
        } else {
            let tens_digit = remainder / 10;
            let ones_digit = remainder % 10;
            result.push_str(tens[tens_digit as usize]);
            if ones_digit > 0 {
                result.push('-');
                result.push_str(ones[ones_digit as usize]);
            }
        }
        result
    }
    // Spell out millions, thousands, and hundreds
    let millions = n / 1_000_000;
    let thousands = (n / 1_000) % 1_000;
    let hundreds = n % 1_000;
    if millions > 0 {
        result.push_str(&spell_less_than_thousand(millions, &ones, &teens, &tens));
        result.push_str(" million");
        if thousands > 0 || hundreds > 0 {
            result.push_str(" ");
        }
    }
    if thousands > 0 {
        result.push_str(&spell_less_than_thousand(thousands, &ones, &teens, &tens));
        result.push_str(" thousand");
        if hundreds > 0 {
            result.push_str(" ");
        }
    }
    if hundreds > 0 {
        result.push_str(&spell_less_than_thousand(hundreds, &ones, &teens, &tens));
    }
    result
}