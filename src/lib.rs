pub mod algorithms;

pub mod sources {
    include!(concat!(env!("OUT_DIR"), "/generated_phf_map.rs"));
}

pub trait Guesser {
    fn guess(&mut self, history: &[Guess]) -> Word;
}

pub struct Wordle {
    answer: Word,
    max_guesses: usize,
}

impl Wordle {
    pub fn new(answer: Word, max_guesses: usize) -> Self {
        Self {
            answer,
            max_guesses,
        }
    }

    pub fn play(
        &self,
        mut guesser: impl Guesser,
        visualize_guesses: impl Fn(&[Guess]) -> (),
    ) -> Option<usize> {
        let mut guesses = Vec::with_capacity(self.max_guesses);
        for guess_number in 1..=self.max_guesses {
            let input = guesser.guess(&guesses);
            guesses.push(Guess::from(&self.answer, &input));

            if input == self.answer {
                visualize_guesses(&guesses);

                return Some(guess_number);
            }
        }

        visualize_guesses(&guesses);
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Correctness {
    Correct,
    Misplaced,
    Wrong,
}

pub type Word = [u8; 5];
pub struct Guess {
    pub word: Word,
    pub mask: [Correctness; 5],
}

impl Guess {
    pub fn from(answer: &Word, word: &Word) -> Self {
        Self {
            word: *word,
            mask: Guess::evaluate(answer, word),
        }
    }

    pub fn evaluate(answer: &Word, word: &Word) -> [Correctness; 5] {
        let mut used_in_answer = [false; 5];
        let mut mask = [Correctness::Wrong; 5];

        // greens
        for (i, (a, w)) in answer.iter().zip(word.iter()).enumerate() {
            if a == w {
                used_in_answer[i] = true;
                mask[i] = Correctness::Correct;
            }
        }

        // yellows
        for (i, w) in word.iter().enumerate() {
            for (j, a) in answer.iter().enumerate() {
                if mask[i] != Correctness::Correct && w == a && !used_in_answer[j] {
                    used_in_answer[j] = true;
                    mask[i] = Correctness::Misplaced;
                    break;
                }
            }
        }

        mask
    }

    pub fn allows_word(&self, candidate: &Word) -> bool {
        // PERF: this is the simple but expensive way to do this, we could add short-circuiting logic here
        Guess::evaluate(candidate, &self.word) == self.mask
    }

    pub fn word_to_string(&'_ self) -> &'_ str {
        unsafe { str::from_utf8_unchecked(&self.word) }
    }

    pub fn mask_to_string(&self) -> String {
        let mut s = String::with_capacity("⬛️".len() * 5);

        for correctness in self.mask {
            let emoji = match correctness {
                Correctness::Correct => "🟩",
                Correctness::Misplaced => "🟨",
                Correctness::Wrong => "⬛️",
            };

            s.push_str(emoji);
        }

        s
    }
}

#[cfg(test)]
mod tests {
    pub use super::*;

    fn w(s: &str) -> Word {
        s.as_bytes().try_into().unwrap()
    }

    mod evaluate {
        use super::*;
        #[test]
        fn all_correct() {
            let answer = w("apple");
            let guess = w("apple");

            let mask = Guess::evaluate(&answer, &guess);

            assert!(mask.iter().all(|m| *m == Correctness::Correct));
        }

        #[test]
        fn all_wrong() {
            let answer = w("apple");
            let guess = w("zzzzz");

            let mask = Guess::evaluate(&answer, &guess);

            assert!(mask.iter().all(|m| *m == Correctness::Wrong));
        }

        #[test]
        fn simple_yellows() {
            let answer = w("abcde");
            let guess = w("eabcd");

            let mask = Guess::evaluate(&answer, &guess);

            assert_eq!(
                mask,
                [
                    Correctness::Misplaced,
                    Correctness::Misplaced,
                    Correctness::Misplaced,
                    Correctness::Misplaced,
                    Correctness::Misplaced,
                ]
            );
        }

        #[test]
        fn green_and_yellow_mix() {
            let answer = w("crate");
            let guess = w("trace");

            let mask = Guess::evaluate(&answer, &guess);

            assert_eq!(
                mask,
                [
                    Correctness::Misplaced,
                    Correctness::Correct,
                    Correctness::Correct,
                    Correctness::Misplaced,
                    Correctness::Correct,
                ]
            );
        }

        #[test]
        fn duplicate_guess_letter_only_one_match() {
            let answer = w("apple");
            let guess = w("ppppp");

            let mask = Guess::evaluate(&answer, &guess);

            assert_eq!(
                mask,
                [
                    Correctness::Wrong,
                    Correctness::Correct,
                    Correctness::Correct,
                    Correctness::Wrong,
                    Correctness::Wrong,
                ]
            );
        }

        #[test]
        fn duplicate_answer_letter_used_once() {
            let answer = w("level");
            let guess = w("allee");

            let mask = Guess::evaluate(&answer, &guess);

            assert_eq!(
                mask,
                [
                    Correctness::Wrong,
                    Correctness::Misplaced,
                    Correctness::Misplaced,
                    Correctness::Correct,
                    Correctness::Misplaced,
                ]
            );
        }
    }

    mod allows {
        use rstest::rstest;

        use super::*;

        #[rstest]
        #[case("binge", "hinge")]
        #[case("haute", "which")]
        #[test]
        fn allows_answer(#[case] answer: &str, #[case] guess: &str) {
            let answer = w(answer);
            let guess = w(guess);

            let guess = Guess::from(&answer, &guess);

            assert!(guess.allows_word(&answer), "answer must be allowed")
        }

        #[test]
        fn allows_yellow() {
            let answer = w("blood");
            let guess = w("dough");

            let guess = Guess::from(&answer, &guess);

            assert!(guess.allows_word(&w("older")));
        }

        #[test]
        fn disallows_yellow_in_same_position() {
            let answer = w("craft");
            let guess = w("truss");

            let guess = Guess::from(&answer, &guess);

            assert!(!guess.allows_word(&w("tails")));
        }

        #[test]
        fn allows_unused_letters() {
            let answer = w("abcde");
            let guess = w("fghij");

            let guess = Guess::from(&answer, &guess);

            assert!(
                guess.allows_word(&w("klmno")),
                "no letters shared with guess"
            )
        }

        #[test]
        fn disallows_wrong_letter() {
            let answer = w("johns");
            let guess = w("crate");

            let guess = Guess::from(&answer, &guess);

            assert!(
                !guess.allows_word(&w("bails")),
                "a is used again even though it was proven wrong"
            )
        }

        #[test]
        fn disallows_unused_green() {
            let answer = w("loops");
            let guess = w("froth");

            let guess = Guess::from(&answer, &guess);

            assert!(!guess.allows_word(&w("plume")), "green o is unused")
        }

        #[test]
        fn disallows_yellows_based_on_count() {
            let answer = w("aabbb");
            let guess = w("bbaaa");

            let guess = Guess::from(&answer, &guess);

            assert!(!guess.allows_word(&w("aacca")), "only 2 yellow a in answer")
        }
    }
}
