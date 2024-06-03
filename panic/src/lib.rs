use std::fs::File;

pub fn open_file(s: &str) -> File {
    match File::open(s) {
        Ok(file_open)=>file_open,
        Err(err)=>panic!("File not found")
    }
}

