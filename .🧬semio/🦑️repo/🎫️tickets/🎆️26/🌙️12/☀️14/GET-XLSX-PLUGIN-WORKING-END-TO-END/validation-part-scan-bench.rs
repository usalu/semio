//! 📏 Synthetic fixed-size XML part scan measurements and duplicate checks.
use std::{hint::black_box, time::Instant};

fn scan(paths: &[String], target: &str, width: usize) -> (Option<usize>, bool, usize) {
    let mut found = None;
    let mut next = 0usize;
    let mut turns = 0usize;
    while next < paths.len() {
        let end = (next + width).min(paths.len());
        turns += 1;
        while next < end {
            if paths[next] == target {
                if found.is_some() { return (found, true, turns); }
                found = Some(next);
            }
            next += 1;
        }
    }
    (found, false, turns)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|arg| arg == "--case") {
        let width: usize = args[1].parse().expect("width");
        assert!(width > 0 && args[2].len() <= 256);
        let (found, duplicate, _) = scan(&args[3..], &args[2], width);
        println!("{} {}", found.map_or_else(|| "none".to_owned(), |n| n.to_string()), duplicate);
        return;
    }
    println!("parts,width,scans,ns_per_scan,ns_per_part,turns");
    for count in [8usize, 64, 256, 1024] {
        let mut paths: Vec<String> = (0..count).map(|i| format!("xl/worksheets/{:064}/sheet{i:06}.xml", "sameprefix")).collect();
        let target = paths[count - 1].clone();
        assert!(target.len() <= 256);
        for width in [1usize, 8, 32] {
            let expected = scan(&paths, &target, width);
            assert_eq!(expected, (Some(count - 1), false, count.div_ceil(width)));
            let scans = (200_000 / count).max(128);
            let start = Instant::now();
            for _ in 0..scans { black_box(scan(black_box(&paths), black_box(&target), width)); }
            let ns = start.elapsed().as_nanos() / scans as u128;
            println!("{count},{width},{scans},{ns},{},{turns}", ns / count as u128, turns = expected.2);
        }
        paths[0] = target.clone();
        for width in [1usize, 8, 32] { assert!(scan(&paths, &target, width).1); }
    }
}
