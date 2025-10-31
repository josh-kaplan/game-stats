//!
//! Deal all cards out and have zero cards remaining at the end
//! 
//! Deal 4 cards in row face up
//! Check the last card against the one four cards ago (2 in between)
//! If the same suit, remove the two cards in between
//! If the same rank, remove all four cards
//! Continue until no more moves can be made or all cards are removed
//! 
//! Then put down a 5th card and repeat
//! 

#[cfg(all(target_os = "linux"))]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

use game_stats::deck::Deck;
#[cfg(not(feature = "silent"))]
use colored::Colorize;
use rayon::prelude::*;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

fn main() {
    // 800ms for 1M, 8s for 10M
    // 10M with Rayon 1.2s
    // Allow an optional command-line argument to set the number of games (positional).
    // Usage: the-52-game <n_games>
    let n_games: usize = std::env::args()
        .nth(1)
        .map(|s| {
            s.parse::<usize>().unwrap_or_else(|_| {
                eprintln!("Invalid number of games '{}', using default 100_000_000", s);
                100_000_000usize
            })
        })
        .unwrap_or(100_000_000usize);

    // Print diagnostic information about Rayon configuration
    println!("Available parallelism: {:?}", std::thread::available_parallelism());
    println!("Rayon thread pool size: {}", rayon::current_num_threads());
    println!("Running {} games...", n_games);

    // Keep track of how many times each possible number of remaining cards occurs.
    // Use an Arc of atomics so threads can increment without locking.
    let counts: Arc<Vec<AtomicU64>> = Arc::new((0..=52).map(|_| AtomicU64::new(0)).collect());

    let start = std::time::Instant::now();

    // ORIGINAL
    // Use Rayon to run games in parallel. We'll run n_games iterations, each returns a u8 outcome.
    // (0..n_games)
    //     .into_par_iter()
    //     .for_each_with(
    //         counts.clone(), 
    //         |local_counts, _i| {
    //             let outcome = run_game();
    //             local_counts[outcome as usize]
    //                 .fetch_add(1, Ordering::Relaxed);
    //         }
    //     );

    // LOCAL AGGREGATION VERSION
    // Use fold_with to maintain thread-local state
    let thread_results: Vec<Vec<u64>> = (0..n_games)
        .into_par_iter()
        .fold_with(
            vec![0u64; 53],  // Thread-local counter (no atomics!)
            |mut local_counts, _i| {
                let outcome = run_game();
                local_counts[outcome as usize] += 1;  // Fast local increment
                local_counts
            }
        )
        .collect();  // Collect all thread-local results
    // Now aggregate all thread results (single-threaded, trivial cost)
    for local_counts in thread_results {
        for (i, &count) in local_counts.iter().enumerate() {
            if count > 0 {
                counts[i].fetch_add(count, Ordering::Relaxed);
            }
        }
    }


    let elapsed = start.elapsed();
    println!("Elapsed time: {:.2?} for {} games", elapsed, n_games);
    println!("\nResults:");

    for i in 0_u8..=52_u8 {
        let count = counts[i as usize].load(Ordering::Relaxed);
        if count > 0 {
            let percentage = (count as f64 / n_games as f64) * 100.0;
            println!("  {:2} cards remaining: {:12} games ({:.6}%)", i, count, percentage);
        }
    }
}

fn run_game() -> u8 {
    let mut deck = Deck::new();
    deck.shuffle();

    let mut ptr: i32 = 3;
    let mut round: u32 = 0;
    loop {
        round += 1;
        if round > 100 {
            println!("Too many rounds, breaking out to avoid infinite loop.");
            break;
        }

        #[cfg(not(feature = "silent"))]
        {
            println!("\n+-------------------- Round {round} --------------------+");
            for card in &deck.cards {
                print!("{:?}  ", card);
            }
            println!("");
        }

        // Print pointers
        #[cfg(not(feature = "silent"))]
        {
            for _ in 0..ptr-3 {
                print!("{:}", "    ");
            }
            print!("{:}{:}", "^".bold().blue(), "...".dimmed());
            for _ in ptr-3..ptr-1 {
                print!("{:}", "....".dimmed());
            }
            println!("{:}", "^ ".bold().yellow());
            println!("");
        }

        let ptr_usize = ptr as usize;

        let cur_card = &deck.cards[ptr_usize];
        let cmp_card = &deck.cards[ptr_usize - 3];

        #[cfg(not(feature = "silent"))]
        {
            println!("Comparing {:?} ({}) vs {:?} ({}) ...", cur_card, ptr, cmp_card, ptr - 3);
        }

        if cur_card.suit == cmp_card.suit {
            #[cfg(not(feature = "silent"))]
            {
                println!("Same suit! Removing cards at positions {} and {}", ptr - 2, ptr - 1);
            }
            deck.cards.remove(ptr_usize - 1);
            deck.cards.remove(ptr_usize - 2);
            ptr -= 2;
        } else if cur_card.rank == cmp_card.rank {
            #[cfg(not(feature = "silent"))]
            {
                println!("Same rank! Removing cards at positions {}, {}, {}, {}", ptr - 3, ptr - 2, ptr - 1, ptr);
            }
            deck.cards.remove(ptr_usize);
            deck.cards.remove(ptr_usize - 1);
            deck.cards.remove(ptr_usize - 2);
            deck.cards.remove(ptr_usize - 3);
            ptr -= 4;
        } else {
            #[cfg(not(feature = "silent"))]
            {
                println!("No match. Dealing a new card.");
            }
            ptr += 1;
        }

        // println!("ptr={}", ptr);
        if ptr < 3 {
            ptr = 3
        }
        // println!("corrected ptr={}", ptr);

        if ptr as usize >= deck.cards.len() {
            #[cfg(not(feature = "silent"))]
            {
                println!("Reached the end of the deck.");
            }
            break;
        }
    }

    #[cfg(not(feature = "silent"))]
    {
        println!("\nFinal deck state: {} cards remaining.", deck.cards.len());
    }
    deck.cards.len() as u8
}
