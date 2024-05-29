pub fn first_subword(s: String) -> String {
    let mut new_text: String = String::new();
    let mut first : usize=0;
    for word in s.chars() {
        if word.to_string() == word.to_string().to_uppercase() && first!=0
        {
            break;
        }
        new_text.push_str(&word.to_string());
        first+=1
    }
    new_text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let s1 = String::from("camelCase");
        let s2 = String::from("snake_case");
        let s3 = String::from("PascalCase");
        let s4 = String::from("just");

        let result_cc=first_subword(s1);
        let result_sc=first_subword(s2);
        let result_pc=first_subword(s3);
        let result=first_subword(s4);
        assert_eq!(result_cc, "camel");
        assert_eq!(result_sc, "snake");
        assert_eq!(result_pc, "Pascal");
        assert_eq!(result, "just");

    }
}
