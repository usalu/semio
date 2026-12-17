pub(super) fn check(name: &str) {
    use super::{ALLOCATED, RELEASED, Ordering};

    let mut ledger = RasterResidencyLedger::default();
    let fixture = include_str!("operations.csv");
    for (index, row) in fixture.lines().skip(1).enumerate() {
        let mut fields = row.split(',');
        let action = fields.next().unwrap();
        let operation = fields.next().unwrap().parse::<u64>().unwrap();
        let key = fields.next().unwrap();
        let witness = RasterTextureWitness {
            scene_revision: operation,
            preview_generation: operation,
            operation,
        };
        let alloc_start = ALLOCATED.load(Ordering::Relaxed);
        let release_start = RELEASED.load(Ordering::Relaxed);
        let accepted = match action {
            "begin" => ledger.begin_candidate(witness).is_ok(),
            "publish" => ledger.publish_candidate_key(witness, key).is_ok(),
            "seal" => ledger.seal_candidate(witness).is_ok(),
            "commit" => ledger.commit(witness).is_ok(),
            "abort" => ledger.abort(witness).is_ok(),
            "release" => { ledger.release_previous(); true }
            "remove" => { ledger.remove_key(RasterTextureKey::new(key).unwrap()); true }
            "clear" => { ledger.clear(); true }
            other => panic!("unknown operation {other}"),
        };
        let alloc = ALLOCATED.load(Ordering::Relaxed) - alloc_start;
        let release = RELEASED.load(Ordering::Relaxed) - release_start;
        let (committed, candidate, previous) = ledger.counts();
        let protected = ["old", "shared", "later", "last"].map(|key| {
            u8::from(ledger.protects(RasterTextureKey::new(key).unwrap()))
        });
        let [old, shared, later, last] = protected;
        println!("{name},{index},{},{committed},{candidate},{previous},{old},{shared},{later},{last},{alloc},{release}", u8::from(accepted));
    }
}
