use core::panic;

use rand::Rng;

#[derive(Debug, PartialEq)]
pub enum Suit {
    Heart,
    Diamond,
    Spade,
    Club,
}

#[derive(Debug, PartialEq)]
pub enum Rank {
    Ace,
    King,
    Queen,
    Jack,
    Number(u8),
}

impl Suit {
    pub fn random() -> Suit {
        use Suit::*;
        match rand::thread_rng().gen_range(1, 5) {
            1 => Heart,
            2 => Diamond,
            3 => Club,
            4 => Spade,
            _ => panic!("Suit not exist"),
        }
    }

    pub fn translate(value: u8) -> Suit {
        use Suit::*;

        match value {
            1 => Heart,
            2 => Diamond,
            3 => Spade,
            4 => Club,
            _ => panic!("Value Suit not exist")
        }
    }
}

impl Rank {
    pub fn random() -> Rank {
        use Rank::*;
        let value: u8 = rand::thread_rng().gen_range(1, 14);
        match value {
            1 => Ace,
            2 => Jack,
            3 => King,
            4 => Queen,
            5..=13 => Number(value),
            _ => panic!("Rank not exist"),
        }
    }

    pub fn translate(value: u8) -> Rank {
        use Rank::*;
        match value {
            1 => Ace,
            2..=10 => Number(value),
            11 => Jack,
            12 => Queen,
            13 => King,
            _ => panic!("Problem translate Rank "),
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Card {
    pub suit: Suit,
    pub rank: Rank,
}

pub fn winner_card(card: &Card) -> bool {
    match (&card.suit, &card.rank) {
        (Suit::Spade, Rank::Ace) => true,
        _ => false,
    }
}
