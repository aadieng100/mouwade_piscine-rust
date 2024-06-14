#[derive(Debug, Clone, Eq, PartialEq)]
pub struct GameSession {
    pub id: u32,
    pub p1: (String, u16),
    pub p2: (String, u16),
    pub nb_games: u16
}

impl GameSession {
    pub fn new(id: u32, p1_name: String, p2_name: String, nb_games: u16) -> Box<GameSession> {
        Box::new( GameSession {id,p1:(p1_name,0),p2:(p2_name,0),nb_games})
    }
    pub fn read_winner(&self) -> (String, u16) {
        let (user_p1,score_p1)=&self.p1;
        let (user_p2,score_p2)=&self.p2;
        if score_p1==score_p2{
            return ("Same score! tied".to_string(),*score_p1);
        }else if score_p1>score_p2{
            return (user_p1.to_string(),*score_p1);
        }else{
            return (user_p2.to_string(),*score_p2);
        }
    }
    pub fn update_score(&mut self, user_name: String) {
        let (user_p1,score_p1)=&self.p1;
        let mut count_p1:u16=*score_p1 ;
        let (user_p2,score_p2)=&self.p2;
        let mut count_p2:u16=*score_p2 ;
        if count_p1+count_p2<self.nb_games && count_p1<=self.nb_games/2 && count_p2<=self.nb_games/2{
            if *user_p1 == user_name {
                count_p1+=1;
                self.p1=(user_p1.to_string(),count_p1);
            }else if *user_p2 ==user_name {
                count_p2+=1;
                self.p2=(user_p2.to_string(),count_p2);
            }
        }
        
    }
    pub fn delete(self) -> String {
        format!("game deleted: id -> {}", self.id)
    }
}
