//! 🧪️ Funded preview part staging and stable source custody.
use super::*;

fn grant(d: RetirementDemand) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes,
        maximum_release_bytes: d.release_bytes, maximum_depth: d.depth }
}

fn part(vertices: usize, triangles: usize, edges: usize) -> Box<MeshData> {
    Box::new(MeshData { positions: vec![0.; vertices * 3], normals: vec![0.; vertices * 3],
        indices: vec![0; triangles * 3], vertex_ids: vec![u32::MAX; vertices], face_ids: vec![0; triangles],
        edge_positions: vec![0.; edges * 6], edge_ids: vec![0; edges], ..Default::default() })
}

#[test]
fn stages_fixture_under_grants_and_keeps_stable_addresses() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("fixture.json")).unwrap();
    let mut stage = PreviewPartStage::new(73);
    let mut pointers = Vec::new();
    for row in fixture["parts"].as_array().unwrap() {
        let n = |name| row[name].as_u64().unwrap() as usize;
        let input = part(n("vertices"), n("triangles"), n("edges"));
        let address = std::ptr::from_ref(input.as_ref());
        let (input, receipt) = stage.admit(input, 73, RetainedCloneGrant::default()).unwrap();
        assert_eq!(receipt, RetainedCloneProgress::default());
        assert_eq!(stage.len(), pointers.len());
        let demand = stage.admission_demand();
        let (rest, receipt) = stage.admit(input.unwrap(), 73, grant(demand)).unwrap();
        assert!(rest.is_none());
        assert!(receipt.fits(grant(demand)));
        pointers.push(address);
        for (i, pointer) in pointers.iter().enumerate() { assert_eq!(std::ptr::from_ref(stage.part(i).unwrap()), *pointer); }
    }
    let x = &fixture["totals"];
    let n = |name| x[name].as_u64().unwrap() as usize;
    assert_eq!(stage.counts(), PreviewPartCounts { positions: n("positions"), normals: n("normals"), indices: n("indices"),
        vertex_ids: n("vertexIds"), face_ids: n("faceIds"), edge_positions: n("edgePositions"), edge_ids: n("edgeIds") });
    assert!(stage.part(stage.len()).is_none());
}

#[test]
fn refuses_changed_revision_and_malformed_channels_without_taking_ownership() {
    let mut stage = PreviewPartStage::new(4);
    let demand = stage.admission_demand();
    let original = part(3, 1, 1);
    let address = std::ptr::from_ref(original.as_ref());
    let (_, original) = stage.admit(original, 5, grant(demand)).unwrap_err();
    assert_eq!(std::ptr::from_ref(original.as_ref()), address);
    let mut malformed = original;
    malformed.normals.pop();
    let (_, original) = stage.admit(malformed, 4, grant(demand)).unwrap_err();
    assert_eq!(std::ptr::from_ref(original.as_ref()), address);
    assert!(stage.is_empty());
    assert_eq!(stage.counts(), PreviewPartCounts::default());
}

#[test]
fn cancellation_retires_staged_parts_under_bounded_grants() {
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    use semio_framework_value::effect_fixture as effect;
    let mut stage = PreviewPartStage::new(1);
    for _ in 0..2 {
        let demand = stage.admission_demand();
        assert!(stage.admit(part(3, 1, 2), 1, grant(demand)).unwrap().0.is_none());
    }
    let mut owner = ControlledRetirement::new(stage).unwrap_or_else(|_| panic!("staging retirement unsupported"));
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        let body = 64;
        let budget = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: owner.next_copy_byte_demand().unwrap().max(body),
            maximum_capacity_bytes: owner.next_capacity_byte_demand(body).unwrap(), maximum_release_bytes: owner.next_release_byte_demand().unwrap(),
            maximum_depth: owner.next_depth_demand().unwrap() };
        let work = owner.next_computational_work(body).unwrap().max(1);
        let poll = effect::with_effect(budget, work, &mut None, |effect| owner.step(body, effect));
        let receipt = effect::settled(poll).result.unwrap().progress();
        assert!(receipt.fits(budget));
        assert!(receipt != Default::default() || owner.terminal_is_empty());
    }
    assert!(owner.terminal_is_empty());
}
