pub fn arrange_phrase(phrase: &str) -> String {
    // Split the input phrase into words
    let mut words: Vec<&str> = phrase.split_whitespace().collect();

    // Sort the words based on the embedded number in each word
    words.sort_by_key(|word| {
        // Find the digit in the word and parse it as an integer
        word.chars()
            .find(|c| c.is_digit(10))
            .unwrap()
            .to_digit(10)
            .unwrap()
    });

    // Remove the digits from the words and join them into a single string
    words
        .into_iter()
        .map(|word| word.chars().filter(|c| !c.is_digit(10)).collect::<String>())
        .collect::<Vec<String>>()
        .join(" ")
}
