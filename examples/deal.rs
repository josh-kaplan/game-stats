use game_stats::deck::Deck;


fn main() {
    println!("Running ... \n");

    let mut deck = Deck::new();
    deck.shuffle();

    for c in deck.deal(50) {
        println!("{:?}", c);
    }

    println!("---- Dealing 3 more cards, but only 2 left -----");
    for c in deck.deal(3) {
        println!("{:?}", c);
    }
}
