
#[test]
fn decoded_sections_retire_nested_originals_under_exact_grants() {
    use semio_framework_value::{RetainedCloneGrant, retirement::{RetireOwned, controlled::ControlledRetirement}};
    use semio_framework_value_clone_source_testing::drive;
    use semio_framework_value_testing_allocator::observe_retirement_allocations as observe;
    let row: serde_json::Value = serde_json::from_str(include_str!("🧫️retire.json")).expect("retirement vectors");
    let count = |key: &str| row[key].as_u64().unwrap() as usize;
    let n = count("pathCount");
    let points = count("pointsPerPath");
    let texts = row["texts"].as_array().unwrap();
    let expected = &row["expected"];
    assert_eq!(n, expected["paths"].as_u64().unwrap() as usize);
    assert_eq!(n * points, expected["points"].as_u64().unwrap() as usize);
    assert_eq!(texts.len(), expected["texts"].as_u64().unwrap() as usize);
    assert_eq!(texts.iter().map(|text| text.as_str().unwrap().len()).sum::<usize>(), expected["utf8Bytes"].as_u64().unwrap() as usize);
    assert_eq!(count("insertCount"), expected["inserts"].as_u64().unwrap() as usize);
    assert!(<Section as RetireOwned>::controlled_retirement_supported());
    let (sections, (born, freed)) = observe(|| vec![
        Section::Paths { block: Some(7), layer: None, style: 2, paths: (0..n).map(|i| Path { closed: i % 2 == 0, points: (0..points).map(|j| [i as f64, j as f64]).collect() }).collect() },
        Section::Texts { block: None, layer: Some(0), style: 2, texts: texts.iter().map(|text| Text { matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], anchor: 0, fit: 0.0, text: text.as_str().unwrap().to_owned() }).collect() },
        Section::Inserts((0..count("insertCount")).map(|_| Insert { block: 7, layer: 0, style: 2, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0] }).collect()),
    ]);
    assert_eq!(freed, 0);
    drive::warm();
    let mut owner = ControlledRetirement::retain(sections);
    let zero = RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let (denied, heap) = observe(|| drive::drive(zero, 1 << 16, |effect| owner.step(4096, effect)));
    assert_eq!(denied.result.unwrap().progress(), Default::default());
    assert_eq!(heap, (0, 0));
    let (mut allocated, mut released, mut releases) = (0, 0, 0);
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        let demand = owner.next_demand(4096).expect("retirement demand");
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096.max(demand.copy_bytes), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        let (turn, heap) = observe(|| drive::drive(grant, 1 << 16, |effect| owner.step(grant.maximum_copy_bytes, effect)));
        let progress = turn.result.expect("retirement step").progress();
        assert!(progress.fits(grant));
        assert_eq!(heap, (progress.retained_capacity_bytes, progress.released_bytes));
        allocated += heap.0;
        released += heap.1;
        releases += usize::from(heap.1 != 0);
    }
    assert!(owner.terminal_is_empty());
    assert!(releases > 1, "nested originals must be relinquished in separate turns");
    assert_eq!(released, born + allocated);
    let ((), heap) = observe(|| drop(owner));
    assert_eq!(heap, (0, 0));
}
