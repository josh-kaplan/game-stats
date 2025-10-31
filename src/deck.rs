use colored::Colorize;

#[derive(Debug, Clone)]
pub struct Deck {
    pub cards: Vec<Card>,
}

#[derive(Clone, Copy)]
pub struct Card {
    pub suit: Suit,
    pub rank: Rank,
}

impl std::fmt::Debug for Card {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let suit_c = match self.suit {
            Suit::Hearts => '♥'.to_string(),
            Suit::Diamonds => '♦'.to_string(),
            Suit::Clubs => '♣'.to_string(),
            Suit::Spades => '♠'.to_string(),
        };
        let rank_c = match self.rank {
            Rank::Two => "2".to_string(),
            Rank::Three => "3".to_string(),
            Rank::Four => "4".to_string(),
            Rank::Five => "5".to_string(),
            Rank::Six => "6".to_string(),
            Rank::Seven => "7".to_string(),
            Rank::Eight => "8".to_string(),
            Rank::Nine => "9".to_string(),
            Rank::Ten => "X".to_string(),
            Rank::Jack => "J".to_string(),
            Rank::Queen => "Q".to_string(),
            Rank::King => "K".to_string(),
            Rank::Ace => "A".to_string(),
        };
        let colored_suit_str = match self.suit {
            Suit::Hearts | Suit::Diamonds => format!("{:}", suit_c).bold().red(),
            Suit::Clubs | Suit::Spades => format!("{:}", suit_c).bold().black(),
        };
        write!(f, "{:}{:}", rank_c.bold(), colored_suit_str)
    }
}

#[derive(Debug, Clone, PartialEq, Copy)]
pub enum Suit {
    Hearts,
    Diamonds,
    Clubs,
    Spades,
}

#[derive(Debug, Clone, PartialEq, Copy)]
pub enum Rank {
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
    Ace,
}

impl Deck {
    #[inline]
    pub fn new() -> Self {
        let mut cards = Vec::with_capacity(52);
        for suit in [Suit::Hearts, Suit::Diamonds, Suit::Clubs, Suit::Spades] {
            for rank in [
                Rank::Two,
                Rank::Three,
                Rank::Four,
                Rank::Five,
                Rank::Six,
                Rank::Seven,
                Rank::Eight,
                Rank::Nine,
                Rank::Ten,
                Rank::Jack,
                Rank::Queen,
                Rank::King,
                Rank::Ace,
            ] {
                cards.push(Card { suit, rank });
            }
        }
        Deck { cards }
    }

    #[inline]
    pub fn shuffle(&mut self) {
        use rand::seq::SliceRandom;
        self.cards.shuffle(&mut rand::rng());
    }

    pub fn deal(&mut self, n: u8) -> Vec<Card> {
        let mut result: Vec<Card> = Vec::new();
        for _i in 0..n {
            match self.cards.pop() {
                None => return result,
                Some(card) => result.push(card),
            }
        }
        result
    }
}