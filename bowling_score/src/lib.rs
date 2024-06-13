#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    NotEnoughPinsLeft,
    GameComplete,
}

pub struct BowlingGame {
    rolls: Vec<u16>,
    current_roll: usize,
}

impl BowlingGame {
    pub fn new() -> Self {
        BowlingGame {
            rolls: Vec::with_capacity(21), // Maximum possible rolls in a game
            current_roll: 0,
        }
    }

    pub fn roll(&mut self, pins: u16) -> Result<(), Error> {
        if self.current_roll >= 21 || (self.current_roll >= 20 && self.rolls[self.current_roll - 1] != 10 && self.rolls[self.current_roll - 2] + self.rolls[self.current_roll - 1] < 10) {
            return Err(Error::GameComplete);
        }

        if pins > 10 || (self.current_roll % 2 == 1 && self.rolls[self.current_roll - 1] + pins > 10 && self.current_roll < 18) {
            return Err(Error::NotEnoughPinsLeft);
        }

        self.rolls.push(pins);
        self.current_roll += 1;
        Ok(())
    }

    pub fn score(&self) -> Option<u16> {
        if self.current_roll < 12 {
            return None;
        }

        let mut score = 0;
        let mut frame_index = 0;

        for _frame in 0..10 {
            if self.is_strike(frame_index) {
                if frame_index + 2 >= self.rolls.len() {
                    return None;
                }
                score += 10 + self.strike_bonus(frame_index);
                frame_index += 1;
            } else if self.is_spare(frame_index) {
                if frame_index + 2 >= self.rolls.len() {
                    return None;
                }
                score += 10 + self.spare_bonus(frame_index);
                frame_index += 2;
            } else {
                if frame_index + 1 >= self.rolls.len() {
                    return None;
                }
                score += self.sum_of_balls_in_frame(frame_index);
                frame_index += 2;
            }
        }

        Some(score)
    }

    fn is_strike(&self, frame_index: usize) -> bool {
        self.rolls[frame_index] == 10
    }

    fn is_spare(&self, frame_index: usize) -> bool {
        self.rolls[frame_index] + self.rolls[frame_index + 1] == 10
    }

    fn strike_bonus(&self, frame_index: usize) -> u16 {
        self.rolls[frame_index + 1] + self.rolls[frame_index + 2]
    }

    fn spare_bonus(&self, frame_index: usize) -> u16 {
        self.rolls[frame_index + 2]
    }

    fn sum_of_balls_in_frame(&self, frame_index: usize) -> u16 {
        self.rolls[frame_index] + self.rolls[frame_index + 1]
    }
}