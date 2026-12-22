use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).expect("Error");
    text_analyze(input.trim());
}

fn text_analyze(input: &str) {
    let words: Vec<&str> = input.split_whitespace().collect();

    println!("Words: {:?}", words);
    println!("Word count: {}", words.len());
    println!("Number of characters excluding spaces: {}", input.replace(' ', "").chars().count());

    let mut longest: &str = "";
    for el in words {
        if el.chars().count() > longest.chars().count() {
            longest = el;
        }
    }

    println!("The longest word: {}", longest);
} 