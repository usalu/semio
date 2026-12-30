#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📑️tender/🗿️artifacts/tendering/🧬️native/🧬️mutations/📝️replace-document/🔎️scan.rs"]
mod scan;

use std::{hint::black_box, time::Instant};

fn measure(mut check: impl FnMut(), repetitions: u32) -> f64 {
    let start = Instant::now();
    for _ in 0..repetitions { check(); }
    start.elapsed().as_secs_f64() * 1_000.0 / f64::from(repetitions)
}

fn prior(base: &str, next: &str) -> (usize, usize, usize) {
    let mut start = base.bytes().zip(next.bytes()).take_while(|(a, b)| a == b).count();
    while !base.is_char_boundary(start) || !next.is_char_boundary(start) { start -= 1; }
    let mut end = base[start..].bytes().rev().zip(next[start..].bytes().rev()).take_while(|(a, b)| a == b).count();
    while !base.is_char_boundary(base.len() - end) || !next.is_char_boundary(next.len() - end) { end -= 1; }
    (start, base.len() - start - end, next.len() - end)
}

fn main() {
    for character in ["a", "é", "🐕"] {
        let base = character.repeat(2 * 1024 * 1024 / character.len());
        let mut next = base.clone();
        let middle = base.len() / 2;
        next.replace_range(middle..middle + character.len(), "Z");
        let (base, next) = (base.as_str(), next.as_str());
        let original = measure(|| { black_box(prior(black_box(base), black_box(next))); }, 30);
        let cursor = measure(|| {
            let (base, next) = (black_box(base), black_box(next));
            black_box(scan::DocumentDiffScan::new(base, next).advance_paid(base, next, usize::MAX, || true).unwrap());
        }, 30);
        println!("{character}: previous {original:.3} ms, resumable {cursor:.3} ms");
    }
}
