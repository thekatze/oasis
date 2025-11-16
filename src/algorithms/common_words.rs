use crate::Guesser;

pub struct CommonWords {
    candidates: Vec<([u8; 5], f64)>,
}

impl Default for CommonWords {
    fn default() -> Self {
        Self::new()
    }
}

impl CommonWords {
    pub fn new() -> Self {
        let mut map = crate::sources::WORD_WEIGHTS
            .entries()
            .map(|(word, weight)| (*word, *weight))
            .collect::<Vec<_>>();

        map.sort_by(|l, r| r.1.total_cmp(&l.1));

        Self { candidates: map }
    }
}

impl Guesser for CommonWords {
    fn guess(&mut self, history: &[crate::Guess]) -> crate::Word {
        let Some(last_guess) = history.last() else {
            return self.candidates.first().unwrap().0;
        };

        self.candidates
            .retain(|candidate| last_guess.allows_word(&candidate.0));

        self.candidates
            .first()
            .unwrap_or_else(|| {
                let guesses: Vec<String> = history
                    .iter()
                    .map(|g| g.word_to_string().to_string())
                    .collect();

                panic!("No more guesses. History: {}", guesses.join(", "));
            })
            .0
    }
}
