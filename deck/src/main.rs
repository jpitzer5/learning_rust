use rand::{rng, seq::SliceRandom};

#[derive(Debug)]
struct Deck {
    cards: Vec<String>
}

impl Deck {
    fn new() -> Self {
        let values = ["ace", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "jack", "queen", "king"];
        let suits = ["clubs", "spades", "diamonds", "hearts"];

        let mut cards = vec![];
        for value in values {
            for suit in suits {
                cards.push(format!("{} of {}", value, suit))
            }
        }

        Deck { cards }
    }

    fn shuffle(&mut self) {
        let mut rng = rng();
        self.cards.shuffle(&mut rng)
    }

    fn deal(&mut self, num: usize) -> Vec<String> {
        self.cards.split_off(self.cards.len() - num)
    }
}

fn main() {
    let mut deck = Deck::new();
    deck.shuffle();
    // need to add error handling for passing deal a number greater than the size of the deck
    let hand = deck.deal(5);

    println!("Here is your hand: {:#?}", hand);
    println!("and here is the remaining deck: {:#?}", deck);
}
