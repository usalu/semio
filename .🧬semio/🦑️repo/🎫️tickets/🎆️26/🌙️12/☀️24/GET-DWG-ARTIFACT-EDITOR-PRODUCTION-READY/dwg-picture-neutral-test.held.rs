
#[test]
fn picture_transition_fixture_preserves_existing_patch_decisions() {
    fn heads(value: &str) -> Vec<u64> {
        value.split("|").filter(|item| !item.is_empty()).map(|item| item.parse().unwrap()).collect()
    }
    for row in include_str!("\u{1f9eb}\uFE0Ffixtures/picture-transitions.csv").lines().skip(1) {
        let fields: Vec<_> = row.split(",").collect();
        assert_eq!(fields.len(), 8);
        let fresh = fields[1] == "true";
        let styled = fields[2] == "true";
        let known = fields[3] == "true";
        let same = fields[4] == "true";
        let old = heads(fields[5]);
        let new = heads(fields[6]);
        let regroup = fresh || !styled || !known || !same;
        if !regroup { assert_eq!(old, new, "{}", fields[0]); }
        let original = !fresh && old == new;
        let optimized = !fresh && (!regroup || old == new);
        assert_eq!(original, optimized, "{}", fields[0]);
        assert_eq!(optimized, fields[7] == "patch", "{}", fields[0]);
    }
}
