#![allow(unused)]

use rayon::{ThreadPoolBuilder, prelude::*};

fn single_word_setup(word: oasis::Word) -> ([oasis::Word; 1], fn(&[oasis::Guess])) {
    let words: [oasis::Word; 1] = [word];
    fn visualize(guesses: &[oasis::Guess]) {
        let viz = guesses
            .iter()
            .map(|guess| format!("{}\n{}", guess.word_to_string(), guess.mask_to_string()))
            .collect::<Vec<_>>();
        println!("{}", viz.join("\n"));
    }

    (words, visualize)
}

fn full_benchmark_setup() -> ([oasis::Word; 2309], fn(&[oasis::Guess])) {
    fn visualize(_guesses: &[oasis::Guess]) {}
    (oasis::sources::ANSWERS, visualize)
}

fn main() {
    const MAX_GAME_LENGTH: usize = 6;

    ThreadPoolBuilder::new()
        // TODO: only one thread right now, add multithreading later
        .num_threads(1)
        .build_global()
        .unwrap();

    // let (words, visualize) = single_word_setup(*b"alley");
    let (words, visualize) = full_benchmark_setup();

    let (success, fail, sum) = words
        .into_par_iter()
        .map(|answer| {
            let game = oasis::Wordle::new(answer, MAX_GAME_LENGTH);
            let guesser = oasis::algorithms::CommonWords::new();

            let result = game.play(guesser, visualize);

            match result {
                Some(guesses) => (1, 0, guesses),
                None => (0, 1, MAX_GAME_LENGTH),
            }
        })
        .reduce(
            || (0, 0, 0),
            |acc, el| (acc.0 + el.0, acc.1 + el.1, acc.2 + el.2),
        );

    println!(
        "Finished: {success} successes, {fail} fails, {} average guesses needed.",
        sum as f64 / words.len() as f64
    );
}
