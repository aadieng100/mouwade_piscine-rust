#[derive(Debug, Clone, Eq, PartialEq)]
pub struct CipherError {
    pub validation: bool,
    pub expected: String,
}

impl CipherError {
    pub fn new(validation: bool, expected: String) -> CipherError {
        CipherError { validation, expected }
    }
}

pub fn cipher(original: &str, ciphered: &str) -> Option<Result<bool, CipherError>> {
    let char_mirror = |i: char| -> char {
        match i {
            'a'..='z' => (b'z' - ((i as u8) - b'a')) as char,
            'A'..='Z' => (b'Z' - ((i as u8) - b'A')) as char,
            _ => i,
        }
    };

    let expected: String = original.chars().map(char_mirror).collect();

    if expected == ciphered {
        Some(Ok(true))
    } else if original.is_empty() || ciphered.is_empty() {
        None
    } else {
        Some(Err(CipherError::new(false, expected)))
    }
}
