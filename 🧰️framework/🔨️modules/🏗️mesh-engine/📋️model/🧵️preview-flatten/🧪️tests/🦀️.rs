//! 🧪️ Ordered funded flattening of shared native preview rims.
use super::*;

fn budget(d: RetirementDemand) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes,
        maximum_release_bytes: d.release_bytes, maximum_depth: d.depth }
}

fn read_part(row: &serde_json::Value) -> Box<MeshData> {
    let f = |name| row[name].as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect::<Vec<_>>();
    let u = |name| row[name].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u32).collect::<Vec<_>>();
    let references = row["references"].as_object().unwrap().iter().map(|(key, value)| {
        (key.clone(), value.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_owned()).collect())
    }).collect();
    Box::new(MeshData { positions: f("positions"), normals: f("normals"), indices: u("indices"),
        vertex_ids: u("vertexIds"), face_ids: u("faceIds"), edge_positions: f("edgePositions"), edge_ids: u("edgeIds"),
        component_references: ComponentReferenceTable::from_entries(references), ..Default::default() })
}

#[test]
fn flattens_shared_rims_and_remaps_picks_incrementally() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("fixture.json")).unwrap();
    let mut stage = PreviewPartStage::new(17);
    for row in fixture["parts"].as_array().unwrap() {
        let d = stage.admission_demand();
        assert!(stage.admit(read_part(row), 17, budget(d)).unwrap().0.is_none());
    }
    let mut flatten = PreviewChannelFlatten::new(&stage, 17).unwrap();
    assert_eq!(flatten.step(&stage, 17, RetainedCloneGrant::default()).unwrap(), Default::default());
    assert!(flatten.demand(&stage, 18).is_err());
    for _ in 0..10_000 {
        if flatten.complete() { break; }
        let d = flatten.demand(&stage, 17).unwrap();
        let (receipt, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| flatten.step(&stage, 17, budget(d)));
        let receipt = receipt.unwrap();
        assert_eq!(heap, (receipt.retained_capacity_bytes, receipt.released_bytes));
        assert!(receipt.fits(budget(d)));
        assert_eq!(receipt.copied_items, 1);
    }
    assert!(flatten.complete());
    let demand = flatten.output_demand().unwrap();
    assert!(flatten.take_output(RetainedCloneGrant::default()).unwrap().0.is_none());
    let (output, table) = flatten.take_output(budget(demand)).unwrap().0.unwrap();
    assert!(flatten.output_demand().is_err());
    let expected = &fixture["expected"];
    for (name, actual) in [("indices", &output.indices), ("vertexIds", &output.vertex_ids), ("faceIds", &output.face_ids), ("edgeIds", &output.edge_ids)] {
        assert_eq!(serde_json::to_value(actual).unwrap(), expected[name]);
    }
    for (name, actual) in [("positions", &output.positions), ("normals", &output.normals)] {
        let values: Vec<f64> = actual.iter().map(|x| f64::from(*x)).collect();
        let expected_values: Vec<f64> = expected[name].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        assert_eq!(values, expected_values);
    }
    let edges: Vec<f64> = output.edge_positions.iter().map(|x| f64::from(*x)).collect();
    let expected_edges: Vec<f64> = expected["edgePositions"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
    assert_eq!(edges, expected_edges);
    for (domain, name) in [("face", "faces"), ("edge", "edges"), ("vertex", "vertices")] {
        let labels: Vec<u64> = table.get(domain).unwrap().iter().map(|value| value.parse().unwrap()).collect();
        assert_eq!(serde_json::to_value(labels).unwrap(), expected[name]);
    }
}

#[test]
fn partial_flatten_retires_at_multiple_turns() {
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    use semio_framework_value::effect_fixture as effect;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("fixture.json")).unwrap();
    for stop in [0, 3, 10, 40, 100, 250] {
        let mut stage = PreviewPartStage::new(17);
        for row in fixture["parts"].as_array().unwrap() {
            let d = stage.admission_demand();
            assert!(stage.admit(read_part(row), 17, budget(d)).unwrap().0.is_none());
        }
        let mut flatten = PreviewChannelFlatten::new(&stage, 17).unwrap();
        for _ in 0..stop {
            if flatten.complete() { break; }
            let d = flatten.demand(&stage, 17).unwrap();
            flatten.step(&stage, 17, budget(d)).unwrap();
        }
        let mut owner = ControlledRetirement::new(flatten).unwrap_or_else(|_| panic!("flatten retirement unsupported"));
        for _ in 0..100_000 {
            if owner.terminal_is_empty() { break; }
            let body = 64;
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: owner.next_copy_byte_demand().unwrap().max(body),
                maximum_capacity_bytes: owner.next_capacity_byte_demand(body).unwrap(), maximum_release_bytes: owner.next_release_byte_demand().unwrap(),
                maximum_depth: owner.next_depth_demand().unwrap() };
            let work = owner.next_computational_work(body).unwrap().max(1);
            let poll = effect::with_effect(grant, work, &mut None, |effect| owner.step(body, effect));
            let receipt = effect::settled(poll).result.unwrap().progress();
            assert!(receipt.fits(grant));
            assert!(receipt != Default::default() || owner.terminal_is_empty());
        }
        assert!(owner.terminal_is_empty());
    }
}

#[test]
fn refuses_source_revision_and_local_index_changes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("fixture.json")).unwrap();
    let mut invalid = read_part(&fixture["parts"][0]);
    invalid.indices[0] = 3;
    let mut stage = PreviewPartStage::new(17);
    let d = stage.admission_demand();
    assert!(stage.admit(invalid, 17, budget(d)).unwrap().0.is_none());
    let mut flatten = PreviewChannelFlatten::new(&stage, 17).unwrap();
    assert!(flatten.demand(&stage, 18).is_err());
    let mut rejected = false;
    for _ in 0..1000 {
        let d = flatten.demand(&stage, 17).unwrap();
        if flatten.step(&stage, 17, budget(d)).is_err() { rejected = true; break; }
    }
    assert!(rejected);
}

#[test]
fn copies_plain_channels_in_bounded_funded_slices() {
    let row: serde_json::Value = serde_json::from_str(include_str!("numeric-batches.json")).unwrap();
    let mut stage = PreviewPartStage::new(17);
    let admission = stage.admission_demand();
    assert!(stage.admit(read_part(&row), 17, budget(admission)).unwrap().0.is_none());
    let mut flatten = PreviewChannelFlatten::new(&stage, 17).unwrap();
    let mut slices = Vec::new();
    while !flatten.complete() {
        let d = flatten.demand(&stage, 17).unwrap();
        let plain = matches!(flatten.turn, Turn::Copy(0 | 1));
        if plain && d.copy_bytes > 0 {
            let mut short = budget(d);
            short.maximum_copy_bytes -= 1;
            assert_eq!(flatten.step(&stage, 17, short).unwrap(), Default::default());
            assert_eq!(flatten.demand(&stage, 17).unwrap().copy_bytes, d.copy_bytes);
            slices.push(d.copy_bytes);
        }
        let receipt = flatten.step(&stage, 17, budget(d)).unwrap();
        assert!(receipt.fits(budget(d)));
        if plain { assert_eq!(receipt.copied_bytes, d.copy_bytes); }
    }
    assert_eq!(slices, [256, 8, 256, 8]);
    let (output, _) = flatten.take_output(budget(flatten.output_demand().unwrap())).unwrap().0.unwrap();
    assert_eq!(serde_json::to_value(output.positions).unwrap(), row["positions"]);
    assert_eq!(serde_json::to_value(output.normals).unwrap(), row["normals"]);
}
