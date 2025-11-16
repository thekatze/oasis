use std::io::BufRead;

pub struct ConsoleGuesser;

impl crate::Guesser for ConsoleGuesser {
    fn guess(&mut self, history: &[crate::Guess]) -> crate::Word {
        if let Some(last_guess) = history.last() {
            println!("{}", &last_guess.mask_to_string());
        }

        for line in std::io::stdin().lock().lines() {
            let bytes: Result<crate::Word, _> = line.unwrap().as_bytes().try_into();

            match bytes {
                Ok(bytes) if crate::sources::WORD_WEIGHTS.contains_key(&bytes) => return bytes,
                Ok(_) => println!("Word not in dictionary"),
                Err(_) => println!("Word not 5 characters"),
            }
        }

        panic!("ran out of stdin lines")
    }
}
