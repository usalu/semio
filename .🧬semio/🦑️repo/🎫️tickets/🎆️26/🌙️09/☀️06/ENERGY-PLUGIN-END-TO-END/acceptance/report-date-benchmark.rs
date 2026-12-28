use report_date::date_of;
use std::{hint::black_box, time::Instant};

fn main() {
    let start = black_box((2028, 1, 1));
    let mut checksum = 0u64;
    let begin = Instant::now();
    for _ in 0..100 {
        for hour in 0..8784 {
            let (year, month, day) = date_of(start, black_box(hour));
            checksum += u64::from(year) * 10_000 + u64::from(month) * 100 + u64::from(day);
        }
    }
    println!("{} hours, checksum {}, {:.3} ms", 100 * 8784, checksum, begin.elapsed().as_secs_f64() * 1_000.0);
}
