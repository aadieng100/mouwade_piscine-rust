pub enum Security {
    Unknown,
    High,
    Medium,
    Low,
    BlockServer,
}
pub fn fetch_data(server: Result<String, String>, security_level: Security) -> String {
    match security_level {
        Security::Unknown => server.unwrap(),
        Security::High => server.expect("ERROR: program stops"),
        Security::Medium => server.unwrap_or_else(|_| "WARNING: check the server".to_string()),
        Security::Low => server.unwrap_or_else(|err| format!("Not found: {}", err)),
        Security::BlockServer => match server {
            Ok(message) => panic!("{}", message),
            Err(_) => panic!(),
        },
    }
}
