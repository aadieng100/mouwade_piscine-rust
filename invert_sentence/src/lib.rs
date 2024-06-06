pub fn invert_sentence(string: &str) -> String {
    string.split(' ').rev().collect::<Vec<&str>>().join(" ")
}