//! 🧮️ Independent predicate vector for optional exact Source batch admission.
#[test]
fn optional_batch_requires_independently_free_source_and_headroom() {
    for row in include_str!("history-optional-source.tsv").lines().skip(1) {
        let f: Vec<_> = row.split(char::from(9)).collect();
        let n: Vec<u64> = f[1..].iter().map(|s| s.parse().unwrap()).collect();
        let (items, copy, capacity, release, depth, work, expected) = (n[0],n[1],n[2],n[3],n[4],n[5],n[6]);
        let admitted = items >= 1 + 20 && copy >= 4096 + 1000 && capacity >= 128
            && release >= 32 && depth >= 1 && work >= 2 + 8;
        assert_eq!(admitted, expected == 1, "{}",f[0]);
    }
}
