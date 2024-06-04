use std::collections::HashMap;
use std::num::ParseFloatError;

#[derive(Debug)]
pub struct Flag {
    pub short_hand: String,
    pub long_hand: String,
    pub desc: String,
}

impl Flag {
    pub fn opt_flag(l_h: &str, d: &str) -> Flag {
        Flag {
            short_hand: format!("-{}", l_h.to_string().chars().next().unwrap()),
            long_hand: format!("--{}", l_h.to_string()),
            desc: d.to_string(),
        }
    }
}

pub type Callback = fn(&str, &str) -> Result<String, ParseFloatError>;

#[derive(Debug)]
pub struct FlagsHandler {
    pub flags: HashMap<(String, String), Callback>,
}

impl FlagsHandler {
    pub fn add_flag(&mut self, flag: (String, String), func: Callback) {
        self.flags.insert(flag.clone(), func);
    }
    pub fn exec_func(&mut self, flag: (String, String), argv: &[&str]) -> String {
        self.flags.get(&flag).unwrap()(argv[0],argv[1]).unwrap_or("invalid float literal".to_string())
    }
}

pub fn div(a: &str, b: &str) -> Result<String, ParseFloatError> {
    let a:f32 = a.parse()?;
    let b:f32 = b.parse()?;
    Ok((a/b).to_string())
}
pub fn rem(a: &str, b: &str) -> Result<String, ParseFloatError> {
    let a:f32 = a.parse()?;
    let b:f32 = b.parse()?;
    Ok((a%b).to_string())
}
