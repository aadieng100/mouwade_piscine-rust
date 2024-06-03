use std::fs::File;

pub fn open_file(s: &str) -> File {
    match File::open(s) {
        Ok(file_open)=>file_open,
        Err(_)=>panic!("File not found")
    }
}

