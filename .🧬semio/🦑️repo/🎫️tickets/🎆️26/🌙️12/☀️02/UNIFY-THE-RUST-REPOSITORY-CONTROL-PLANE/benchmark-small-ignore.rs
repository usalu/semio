//! 🃏 Measure the two structural inventory rules against the captured checkout paths.
use semio_framework_repo_workspace::{Pattern, PatternSet};
use std::{env,fs,time::Instant};

fn main() {
    let paths = fs::read_to_string(env::args_os().nth(1).unwrap()).unwrap();
    let patterns = ["**/node_modules/**", "**/node_modules", "**/node_modules/", "**/.venv/**", "**/.venv", "**/.venv/"];
    let mut set = PatternSet::default();
    let mut linear = Vec::new();
    for value in patterns {
        let pattern = Pattern::compile(value).unwrap();
        set.push(pattern.clone(), true);
        linear.push(pattern);
    }
    for index in 0..8 {
        let start = Instant::now();
        let hits: Vec<u8> = paths.lines().map(|path| u8::from(if index % 2 == 0 { set.matches_normalized(path) } else { linear.iter().any(|p| p.matches_repository_path(path)) })).collect();
        println!("{} {} {}",index,start.elapsed().as_micros(),hits.iter().map(|&v| u32::from(v)).sum::<u32>());
        if index % 2 == 0 {
            assert!(paths.lines().zip(hits).all(|(p,h)| u8::from(linear.iter().any(|x| x.matches_repository_path(p)))==h));
        }
    }
}
