#[derive(Debug)]

pub enum Security {
	Unknown,
	High,
	Medium,
	Low,
	BlockServer,
}

pub fn fetch_data(server: Result<String, String>, security_level: Security) -> String {
    use Security::*;
    match security_level {
        Unknown=>server.unwrap(),
        High=>server.expect("ERROR: program stops"),
        Medium =>server.unwrap_or("WARNING: check the server".to_string()),
        Low => server.unwrap_or_else(|err| format!("Not found: {}",err)),
        BlockServer =>match server{
            Ok(msg)=>panic!("{}",msg),
            Err(_)=>panic!()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result_medium_ok:String = fetch_data(Ok("server1.com".to_string()), Security::Medium);
        let result_medium_err:String=fetch_data(Err(String::new()), Security::Medium);
        assert_eq!(result_medium_ok, "server1.com".to_string());
        assert_eq!(result_medium_err, "WARNING: check the server");
    }
}
