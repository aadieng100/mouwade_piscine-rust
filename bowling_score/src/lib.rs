#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    NotEnoughPinsLeft,
    GameComplete,
}

pub struct BowlingGame {
    rolls: Vec<u16>,
    current_roll: usize,
    is_complete: bool,
}

impl BowlingGame {
    pub fn new() -> Self {
        BowlingGame {
            rolls: vec![0; 21], // maximum possible rolls in a game
            current_roll: 0,
            is_complete: false,
        }
    }

    pub fn roll(&mut self, pins: u16) -> Result<(), Error> {
        if self.is_complete {
            return Err(Error::GameComplete);
        }

        if pins > 10 {
            return Err(Error::NotEnoughPinsLeft);
        }

        if self.current_roll % 2 == 0 && self.current_roll < 18 {
            if pins > 10 {
                return Err(Error::NotEnoughPinsLeft);
            }
            self.rolls[self.current_roll] = pins;
            if pins == 10 { // strike
                self.current_roll += 2;
            } else {
                self.current_roll += 1;
            }
        } else if self.current_roll % 2 == 1 && self.current_roll < 18 {
            if pins + self.rolls[self.current_roll - 1] > 10 {
                return Err(Error::NotEnoughPinsLeft);
            }
            self.rolls[self.current_roll] = pins;
            self.current_roll += 1;
        } else if self.current_roll >= 18 {
            if self.current_roll == 18 || self.current_roll == 19 { // 10th frame
                self.rolls[self.current_roll] = pins;
                self.current_roll += 1;
            } else if self.current_roll == 20 {
                if self.rolls[18] == 10 || self.rolls[18] + self.rolls[19] == 10 {
                    self.rolls[self.current_roll] = pins;
                    self.is_complete = true;
                } else {
                    return Err(Error::NotEnoughPinsLeft);
                }
            }
        }

        if self.current_roll >= 20 {
            self.is_complete = true;
        }

        Ok(())
    }

    pub fn score(&self) -> Option<u16> {
        if !self.is_complete {
            return None;
        }

        let mut score = 0;
        let mut frame_index = 0;

        for frame in 0..10 {
            if self.rolls[frame_index] == 10 { // strike
                score += 10 + self.rolls[frame_index + 1] + self.rolls[frame_index + 2];
                frame_index += 1;
            } else if self.rolls[frame_index] + self.rolls[frame_index + 1] == 10 { // spare
                score += 10 + self.rolls[frame_index + 2];
                frame_index += 2;
            } else {
                score += self.rolls[frame_index] + self.rolls[frame_index + 1];
                frame_index += 2;
            }
        }

        Some(score)
    }
}

fn main() -> Result<(), Error> {
    let mut game = BowlingGame::new();
    game.roll(0)?; // frame 1
    game.roll(10)?; // frame 1: spare
    game.roll(10)?; // frame 2: strike
    game.roll(5)?; // frame 3
    game.roll(5)?; // frame 3: spare
    game.roll(10)?; // frame 4: strike
    game.roll(10)?; // frame 5: strike
    game.roll(10)?; // frame 6: strike
    game.roll(10)?; // frame 7: strike
    game.roll(10)?; // frame 8: strike
    game.roll(10)?; // frame 9: strike
    game.roll(10)?; // frame 10: strike
    game.roll(2)?; // fill ball 1
    game.roll(8)?; // fill ball 2
    println!("{:?}", game.score());

    let mut perfect_game = BowlingGame::new();
    for _ in 0..12 {
        perfect_game.roll(10)?;
    }
    println!("{:?}", perfect_game.score());
    Ok(())
}
