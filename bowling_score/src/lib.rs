#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    NotEnoughPinsLeft,
    GameComplete,
}

pub struct BowlingGame {
    rolls: Vec<u16>,
    current_frame: usize,
    is_first_roll: bool,
    extra_rolls: u16,
}

impl BowlingGame {
    pub fn new() -> Self {
        BowlingGame {
            rolls: Vec::new(),
            current_frame: 1,
            is_first_roll: true,
            extra_rolls: 0,
        }
    }

    pub fn roll(&mut self, pins: u16) -> Result<(), Error> {
        if self.current_frame > 10 && self.extra_rolls == 0 {
            return Err(Error::GameComplete);
        }
        
        if self.game_complete {
            return Err(Error::GameComplete);
        }

        if self.current_frame > 10 && self.extra_rolls > 0 {
            self.extra_rolls -= 1;
            self.rolls.push(pins);
            return Ok(());
        }

        if self.current_roll >= 21 || (self.current_roll >= 20 && !self.is_extra_roll_allowed()) {
            self.game_complete = true;
            return Err(Error::GameComplete);
        }

        if pins > 10 {
            return Err(Error::NotEnoughPinsLeft);
        }

        if self.current_frame <= 10 {
            if self.is_first_roll {
                if pins == 10 {
                    self.rolls.push(pins);
                    if self.current_frame == 10 {
                        self.extra_rolls = 2;
                    }
                    self.current_frame += 1;
                } else {
                    self.rolls.push(pins);
                    self.is_first_roll = false;
                }
            } else {
                if self.rolls.last().unwrap() + pins > 10 {
                    return Err(Error::NotEnoughPinsLeft);
                }
                self.rolls.push(pins);
                if self.current_frame == 10 {
                    self.extra_rolls = if self.rolls[self.rolls.len() - 2] == 10 { 2 } else { 1 };
                }
                self.current_frame += 1;
                self.is_first_roll = true;
            }
        }

        Ok(())
    }

    pub fn score(&self) -> Option<u16> {
        if self.current_frame <= 10 || (self.current_frame == 11 && self.extra_rolls > 0) {
            return None;
        }

        let mut score = 0;
        let mut roll_index = 0;

        for _ in 0..10 {
            if self.rolls[roll_index] == 10 {
                score += 10 + self.strike_bonus(roll_index);
                roll_index += 1;
            } else if self.rolls[roll_index] + self.rolls[roll_index + 1] == 10 {
                score += 10 + self.spare_bonus(roll_index);
                roll_index += 2;
            } else {
                score += self.rolls[roll_index] + self.rolls[roll_index + 1];
                roll_index += 2;
            }
        }

        Some(score)
    }

    fn strike_bonus(&self, roll_index: usize) -> u16 {
        self.rolls[roll_index + 1] + self.rolls[roll_index + 2]
    }

    fn spare_bonus(&self, roll_index: usize) -> u16 {
        self.rolls[roll_index + 2]
    }
}