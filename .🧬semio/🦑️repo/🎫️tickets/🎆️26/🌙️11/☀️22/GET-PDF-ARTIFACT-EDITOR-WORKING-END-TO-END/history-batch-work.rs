//! 🔬️ Standalone reference for Source-offered work and invocation handoff.
fn selection(scope: u64) -> (u64, bool) {
    let child = scope.saturating_sub(1).min(4096);
    (child, child >= 64)
}
#[test]
fn language_neutral_source_offers_preserve_handoff_and_cap() {
    for row in include_str!("history-batch-work.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split(char::from(9)).map(|n| n.parse::<u64>().unwrap()).collect();
        assert_eq!(selection(fields[0]), (fields[1], fields[2] == 1), "{row}");
        if fields[1] > 0 { assert!(fields[1] + 1 <= fields[0]); }
    }
}
