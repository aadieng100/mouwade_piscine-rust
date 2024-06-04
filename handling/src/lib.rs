
use std::io::Write;
use std::fs::OpenOptions;

pub fn open_or_create(file: &str, content: &str) {
    let mut file_open = match OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .open(file) {
                Ok(msg)=>msg,
                Err(err)=>panic!("{}",err)
            };
    file_open.write_all(content.as_bytes()).expect("write problem");
}
