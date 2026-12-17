use std::io::{self, BufRead};

fn main() {
    for word in io::stdin().lock().lines() {
        let word = word.unwrap();
        let value = f64::from_bits(u64::from_str_radix(&word, 16).unwrap());
        println!("{value}");
    }
}
