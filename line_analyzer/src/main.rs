use std::io;

fn get_string() -> String {
    let mut line = String::new();

    io::stdin()
        .read_line(&mut line)
        .expect("expected a string as an input");

    line.trim_end().to_string()
}

fn get_counts(s: &String) -> (usize, usize) {

    let words_count = s.split_whitespace().count();
    let chars_count = s.chars().count();

    (words_count, chars_count)
}

fn main() {
    let s = get_string();
    let wc: usize;
    let cc: usize;
    (wc, cc) = get_counts(&s);
    println!("Words: {}", wc);
    println!("Characters: {}", cc);
    println!("Original: [{}]", s);
}
