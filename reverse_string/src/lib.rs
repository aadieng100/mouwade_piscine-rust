pub fn rev_str(input: &str) -> String {
    let mut word_rev = String::new();
    let mut tab_words_rev : Vec<char> = vec![];

    for word in input.chars(){
        tab_words_rev.push(word);
    }

    for word in tab_words_rev.into_iter().rev() {
        word_rev.push(word);
    }

    word_rev
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = rev_str("I have a nice car!");
        assert_eq!(result, "!rac ecin a evah I");
    }
}
