use std::{collections::BTreeMap, hint::black_box, time::Instant};
fn main() {
    for n in [200, 2000, 10000] {
        let bins: Vec<_> = (0..n).map(|i| ("c", i, i as f64)).collect();
        let rows: Vec<_> = (0..n).rev().collect();
        let t = Instant::now();
        let old: Vec<_> = rows.iter().map(|copy| bins.iter().find(|bin| bin.0 == "c" && bin.1 == *copy).unwrap().2).collect();
        let old_ms = t.elapsed().as_secs_f64()*1000.0;
        let t = Instant::now();
        let mut index = BTreeMap::new();
        for bin in &bins { index.entry((bin.0, bin.1)).or_insert(bin.2); }
        let new: Vec<_> = rows.iter().map(|copy| *index.get(&("c", *copy)).unwrap()).collect();
        let new_ms = t.elapsed().as_secs_f64()*1000.0;
        assert_eq!(black_box(old), black_box(new));
        println!("{n}: linear {old_ms:.3} ms; indexed {new_ms:.3} ms");
    }
}
