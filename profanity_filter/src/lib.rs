#[derive(Debug)]

pub struct Message {
    content: String,
    user: String
}

impl Message {
    pub fn new(ms: String, u: String) -> Message {
        Message {content: ms ,user: u }
    }
    pub fn send_ms(&self) -> Option<&str> {
        println!("Message de {}",self.user);
        let illegal_msg = self.content.contains("stupid")||self.content.is_empty();
        match illegal_msg {
            true=> None,
            false=> Some(&self.content)
        }
    }
}

pub fn check_ms(ms: &Message) -> (bool, &str) {
    match Message::send_ms(&ms){
        Some(content) => (true,content),
        None => (false,"ERROR: illegal")
    }
}