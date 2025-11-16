use std::{
    env,
    fs::{File, read_to_string},
    io::{BufWriter, Write},
    path::Path,
};

fn write_phf_to_file(file: &mut BufWriter<File>) {
    println!("cargo::rerun-if-changed=wordle_words_with_weights.txt");
    let mut map = phf_codegen::Map::new();

    let weights_file = read_to_string("./wordle_words_with_weights.txt")
        .expect("wordle_words_with_weights.txt not found");
    for (word, weight) in weights_file.lines().filter_map(|line| {
        let (word, weight) = line.split_once(' ')?;

        let word_bytes: [u8; 5] = word.as_bytes().try_into().expect("word not length 5");
        Some((word_bytes, format!("{weight}.0")))
    }) {
        map.entry(word, weight);
    }

    writeln!(
        file,
        "pub static WORD_WEIGHTS: phf::Map<[u8; 5], f64> = {};",
        map.build(),
    )
    .unwrap();
}

fn write_answers_to_file(file: &mut BufWriter<File>) {
    println!("cargo::rerun-if-changed=answers.txt");
    let answers_file = read_to_string("./answers.txt").expect("answers.txt not found");

    // 6 chars per answer in the file, rust format in the for loop has 11 chars
    let mut answers = String::with_capacity(answers_file.len() * 2);

    let mut answer_count = 0;
    for word in answers_file.lines() {
        answer_count += 1;
        answers.push_str(&format!("*b\"{word}\",\n"));
    }

    writeln!(
        file,
        "pub static ANSWERS: [[u8; 5]; {answer_count}] = [\n{answers}\n];",
    )
    .unwrap();
}

fn main() {
    let path = Path::new(&env::var("OUT_DIR").unwrap()).join("generated_phf_map.rs");
    let mut file = BufWriter::new(File::create(&path).unwrap());

    write_phf_to_file(&mut file);
    write_answers_to_file(&mut file);
}
