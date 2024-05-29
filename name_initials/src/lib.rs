pub fn initials(names: Vec<&str>) -> Vec<String> {
    let mut name_initial : Vec<String> = vec![];
    for name in names {
        let mut s = String::new();
        let nbr_name: Vec<_> = name.match_indices(" ").collect();
        let mut count = 0;
        for name_split in name.split(" ") {
            let c = name_split.chars().next();
            s.push_str(&c.unwrap().to_string());
            if count < nbr_name.len() {
                s.push_str(". ");
            } else {
                s.push_str(".");
            }
            count += 1
        }
        name_initial.push(s);
    }
    name_initial
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let names = vec!["Ahmed Mouhamed Wade"];
        let result = initials(names);
        assert_eq!(result, ["A. M. W."]);
    }
}
