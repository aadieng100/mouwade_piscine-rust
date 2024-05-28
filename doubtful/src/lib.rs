pub fn doubtful(s: &mut String)-> String{
    s.push_str("?") ;
    s.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let mut s = String::from("Hello");
        let result =doubtful(&mut s);
        assert_eq!(result, "Hello?");
    }
}
