//! 🃏 Evaluates the ordered repository ignore rules over a fixed physical source roster.
use semio_framework_repo_workspace::GitIgnore;
use std::{env,fs,io::{self,Write},time::Instant};

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let rules = fs::read_to_string(&args[0]).unwrap();
    let paths = fs::read_to_string(&args[1]).unwrap();
    let ignore = GitIgnore::compile_lines(rules.lines());
    let start = Instant::now();
    let matches: Vec<_> = paths.lines().map(|path| u8::from(ignore.matches_path(path))).collect();
    eprintln!("{}", start.elapsed().as_micros());
    io::stdout().write_all(&matches).unwrap();
}
