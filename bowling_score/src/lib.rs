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
            rolls: vec![0; 21], // Maximum possible rolls in a game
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

        // Check if current roll is valid based on the previous roll in the frame
        if self.current_roll % 2 == 1 && self.rolls[self.current_roll - 1] + pins > 10 && self.current_roll < 18 {
            return Err(Error::NotEnoughPinsLeft);
        }

        // Record the roll
        self.rolls[self.current_roll] = pins;
        self.current_roll += 1;

        // Check if the game is complete
        if self.current_roll >= 20 && !self.is_final_frame_fill_balls_needed() {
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

        for _ in 0..10 {
            if self.is_strike(frame_index) {
                score += 10 + self.strike_bonus(frame_index);
                frame_index += 1;
            } else if self.is_spare(frame_index) {
                score += 10 + self.spare_bonus(frame_index);
                frame_index += 2;
            } else {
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

    fn is_final_frame_fill_balls_needed(&self) -> bool {
        let frame_index = 18;
        if self.is_strike(frame_index) {
            self.current_roll == 21
        } else if self.is_spare(frame_index) {
            self.current_roll == 20
        } else {
            false
        }
    }
}