//! 🧪️ Compact Curve quantity events preserve authored rows and fit the Store wire.
use crate::schema::snapshot::{Nest2dLinearElement, Nest2dLinearSnapshot, Nest2dSnapshot};
use crate::schema::mutations::{Nest2dMutation, inverse_nest2d_mutation};
use crate::schema::mutations::set_linear_group_quantity::SetLinearGroupQuantity;

fn fixture() -> serde_json::Value { serde_json::from_str(include_str!("🔣️.json")).unwrap() }
fn plan(count: u32) -> Nest2dSnapshot {
    let mut snapshot = Nest2dSnapshot::default();
    snapshot.rules.linear = Some(Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0.0,0.0],[100_000.0,0.0]], elements: (0..count).map(|copy| Nest2dLinearElement { part_id: "beam".into(), copy, start: [0.0,0.0], end: [1.0,0.0], pinned_distance: None }).collect(), gap: 0.0 });
    snapshot
}
fn apply(base: &Nest2dSnapshot, operation: &Nest2dMutation) -> Nest2dSnapshot { semio_os_kernel::apply_mutation(base, operation).unwrap().0 }
fn wire(operation: &Nest2dMutation) -> Vec<u8> { crate::standards::v1::subsets::any::io::binary::mutations::encode_op(operation).unwrap() }

#[test]
fn new_group_keeps_the_existing_large_inventory_and_has_a_small_inverse() {
    let law = fixture();
    let id = law["newGroup"].as_str().unwrap().to_string();
    let base = plan(law["largeRows"].as_u64().unwrap() as u32);
    let edit = SetLinearGroupQuantity::new_group(&base, id.clone()).unwrap();
    assert_eq!((edit.expected, edit.quantity, edit.runs.len()), (0, 1, 1));
    let operation = Nest2dMutation::SetLinearGroupQuantity(edit.clone());
    let after = apply(&base, &operation);
    let (added, original) = after.rules.linear.as_ref().unwrap().elements.split_last().unwrap();
    assert_eq!(original, base.rules.linear.as_ref().unwrap().elements.as_slice());
    assert_eq!((&added.part_id, added.copy, added.end[0]), (&id, 0, law["newGroupLength"].as_f64().unwrap()));
    let inverse = inverse_nest2d_mutation(&base, &operation).unwrap();
    let limit = law["wireLimit"].as_u64().unwrap() as usize;
    assert!(wire(&operation).len() <= limit);
    assert!(wire(&inverse[0]).len() <= limit);
    assert_eq!(apply(&after, &inverse[0]), base);
    assert!(edit.successor::<Nest2dMutation>(&after).is_err());
    assert!(SetLinearGroupQuantity::new_group(&after, "another".into()).is_err());
    assert!(SetLinearGroupQuantity::new_group(&base, "beam".into()).is_err());
}

#[test]
fn large_group_quantity_is_compact_and_round_trips() {
    let law = fixture(); let size = law["largeRows"].as_u64().unwrap() as u32; let limit = law["wireLimit"].as_u64().unwrap() as usize;
    let base = plan(size); let edit = SetLinearGroupQuantity::from_snapshot(&base, "beam".into(), law["growth"].as_u64().unwrap() as u32).unwrap().unwrap();
    let operation = Nest2dMutation::SetLinearGroupQuantity(edit); let after = apply(&base, &operation);
    assert!(<Nest2dMutation as semio_os_kernel::Mutation<Nest2dSnapshot>>::sync_bounded(&operation));
    let old = Nest2dMutation::ChangeLinear(crate::schema::mutations::change_linear::ChangeLinear { expected: base.rules.linear.clone().unwrap(), replacement: after.rules.linear.clone().unwrap() });
    let old_wire = wire(&old); let compact_wire = wire(&operation);
    println!("old={} compact={} cap={} rows-before={} rows-after={}", old_wire.len(), compact_wire.len(), limit, base.rules.linear.as_ref().unwrap().elements.len(), after.rules.linear.as_ref().unwrap().elements.len());
    assert_eq!(crate::standards::v1::subsets::any::io::binary::mutations::decode_op(&old_wire).unwrap(), old);
    assert!(compact_wire.len() <= limit);
    let inverse = inverse_nest2d_mutation(&base, &operation).unwrap(); assert_eq!(inverse.len(),1); assert!(wire(&inverse[0]).len() <= limit);
    assert_eq!(apply(&after, &inverse[0]),base); assert_eq!(apply(&base,&operation),after);
    let encoded = wire(&operation); assert_eq!(crate::standards::v1::subsets::any::io::binary::mutations::decode_op(&encoded).unwrap(),operation);
    let text = crate::standards::v1::subsets::any::io::text::mutations::print_op(&operation);
    assert_eq!(crate::standards::v1::subsets::any::io::text::mutations::parse_op(&text).unwrap(),operation);
}

#[test]
fn varied_group_quantity_exposes_full_plan_wire_limit() {
    let law = fixture(); let size = law["largeRows"].as_u64().unwrap() as u32; let limit = law["wireLimit"].as_u64().unwrap() as usize;
    let mut base = plan(size);
    for row in &mut base.rules.linear.as_mut().unwrap().elements {
        let x = f64::from(row.copy) / 8.0;
        row.start = [x, x / 7.0]; row.end = [x + 1.0, x / 7.0 + 1.0];
    }
    let operation = Nest2dMutation::SetLinearGroupQuantity(SetLinearGroupQuantity::from_snapshot(&base, "beam".into(), law["growth"].as_u64().unwrap() as u32).unwrap().unwrap());
    let after = apply(&base, &operation);
    let old = Nest2dMutation::ChangeLinear(crate::schema::mutations::change_linear::ChangeLinear { expected: base.rules.linear.clone().unwrap(), replacement: after.rules.linear.clone().unwrap() });
    let old_bytes = wire(&old).len(); let new_bytes = wire(&operation).len();
    println!("varied old={old_bytes} compact={new_bytes} cap={limit}");
    assert!(old_bytes > limit); assert!(new_bytes <= limit);
    let inverse = inverse_nest2d_mutation(&base, &operation).unwrap(); assert_eq!(apply(&after, &inverse[0]), base);
}

#[test]
fn large_uniform_shrink_and_undo_fit_the_wire() {
    let law = fixture(); let base = plan(law["growth"].as_u64().unwrap() as u32);
    let operation = Nest2dMutation::SetLinearGroupQuantity(SetLinearGroupQuantity::from_snapshot(&base, "beam".into(), 1).unwrap().unwrap());
    let after = apply(&base, &operation); let inverse = inverse_nest2d_mutation(&base, &operation).unwrap(); let limit = law["wireLimit"].as_u64().unwrap() as usize;
    assert!(wire(&operation).len() <= limit); assert!(wire(&inverse[0]).len() <= limit); assert_eq!(apply(&after, &inverse[0]), base);
}

#[test]
fn shrink_keeps_pins_and_refuses_a_new_pin_on_a_removed_copy() {
    let mut base = plan(3); base.rules.linear.as_mut().unwrap().elements[2].pinned_distance = Some(fixture()["pinDistance"].as_f64().unwrap());
    let edit = SetLinearGroupQuantity::from_snapshot(&base, "beam".into(), 1).unwrap().unwrap(); let operation = Nest2dMutation::SetLinearGroupQuantity(edit.clone());
    let after = apply(&base,&operation); let remaining = &after.rules.linear.as_ref().unwrap().elements;
    assert_eq!(remaining.len(),1); assert_eq!(remaining[0].copy,2); assert!(remaining[0].pinned_distance.is_some());
    let inverse = inverse_nest2d_mutation(&base,&operation).unwrap(); assert_eq!(apply(&after,&inverse[0]),base);
    let mut peer = base.clone(); peer.rules.linear.as_mut().unwrap().elements[1].pinned_distance = Some(8.0);
    assert!(edit.successor::<Nest2dMutation>(&peer).is_err());
    assert!(SetLinearGroupQuantity::from_snapshot(&base,"beam".into(),0).is_err());
}

#[test]
fn untouched_peer_rows_survive_and_stale_group_count_conflicts() {
    let mut base = plan(3);
    base.rules.linear.as_mut().unwrap().elements.push(Nest2dLinearElement { part_id: "other".into(), copy: 0, start: [0.0,0.0], end: [2.0,0.0], pinned_distance: None });
    let edit = SetLinearGroupQuantity::from_snapshot(&base, "beam".into(), 2).unwrap().unwrap();
    let operation = Nest2dMutation::SetLinearGroupQuantity(edit.clone());
    let mut peer = base.clone(); peer.rules.linear.as_mut().unwrap().elements[3].end = [3.0,0.0];
    let after = apply(&peer,&operation); assert_eq!(after.rules.linear.as_ref().unwrap().elements.last().unwrap().end,[3.0,0.0]);
    let inverse = inverse_nest2d_mutation(&peer,&operation).unwrap(); assert_eq!(apply(&after,&inverse[0]),peer);
    peer.rules.linear.as_mut().unwrap().elements.pop(); assert!(edit.successor::<Nest2dMutation>(&peer).is_err());
}

#[test]
fn compact_pin_wire_inverse_and_peer_guards() {
    use crate::schema::mutations::change_linear::{LinearPinChange, SetLinearPins};
    let law: serde_json::Value = serde_json::from_str(include_str!("pin.json")).unwrap();
    let mut base = plan(law["largeRows"].as_u64().unwrap() as u32);
    for row in &mut base.rules.linear.as_mut().unwrap().elements { let x = f64::from(row.copy) / 8.0; row.start = [x, 0.0]; row.end = [x + 1.0, 0.0]; }
    assert_eq!(crate::schema::snapshot::linear_curve_identity(&base.rules.linear.as_ref().unwrap().curve), law["curveIdentity"].as_str().unwrap());
    let index = law["copy"].as_u64().unwrap() as usize;
    let expected = base.rules.linear.as_ref().unwrap().elements[index].clone();
    let edit = SetLinearPins { changes: vec![LinearPinChange { expected, replacement: Some(law["distance"].as_f64().unwrap()) }], expected_curve: Some(crate::schema::snapshot::linear_curve_identity(&base.rules.linear.as_ref().unwrap().curve)) };
    let operation = Nest2dMutation::SetLinearPins(edit.clone());
    let mut peer = base.clone(); peer.rules.linear.as_mut().unwrap().elements[law["peerCopy"].as_u64().unwrap() as usize].pinned_distance = law["peerDistance"].as_f64();
    let after = apply(&peer, &operation);
    assert_eq!(edit.plan_after(peer.rules.linear.as_ref().unwrap()).as_ref(), after.rules.linear.as_ref());
    let next = SetLinearPins { changes: vec![LinearPinChange { expected: peer.rules.linear.as_ref().unwrap().elements[3].clone(), replacement: Some(20.0) }], expected_curve: edit.expected_curve.clone() };
    let combined = next.plan_after(after.rules.linear.as_ref().unwrap()).unwrap();
    assert_eq!((combined.elements[index].pinned_distance, combined.elements[3].pinned_distance), (Some(5.0), Some(20.0)));
    let limit = law["wireLimit"].as_u64().unwrap() as usize;
    let old = Nest2dMutation::ChangeLinear(crate::schema::mutations::change_linear::ChangeLinear { expected: peer.rules.linear.clone().unwrap(), replacement: after.rules.linear.clone().unwrap() });
    assert!(wire(&old).len() > limit); assert!(wire(&operation).len() < limit);
    let inverse = inverse_nest2d_mutation(&peer, &operation).unwrap(); assert_eq!(inverse.len(), 1); assert!(wire(&inverse[0]).len() < limit);
    assert_eq!(apply(&after, &inverse[0]), peer); assert_eq!(apply(&apply(&after, &inverse[0]), &operation), after);
    let encoded = wire(&operation); assert_eq!(crate::standards::v1::subsets::any::io::binary::mutations::decode_op(&encoded).unwrap(), operation);
    let text = crate::standards::v1::subsets::any::io::text::mutations::print_op(&operation); assert_eq!(crate::standards::v1::subsets::any::io::text::mutations::parse_op(&text).unwrap(), operation);
    let mut conflict = peer.clone(); conflict.rules.linear.as_mut().unwrap().elements[index].end[0] += 1.0;
    assert!(edit.successor::<Nest2dMutation>(&conflict).is_err());
    assert!(inverse_nest2d_mutation(&conflict, &operation).unwrap().is_empty());
    let mut moved_curve = peer.clone(); moved_curve.rules.linear.as_mut().unwrap().curve[1][1] = 1.0;
    assert!(edit.successor::<Nest2dMutation>(&moved_curve).is_err());
    assert!(edit.plan_after(moved_curve.rules.linear.as_ref().unwrap()).is_none());
    let unpin = &inverse[0]; let mut moved_after = after.clone(); moved_after.rules.linear.as_mut().unwrap().curve[1][1] = 1.0;
    let unpinned = apply(&moved_after, unpin);
    assert_eq!(unpinned.rules.linear.as_ref().unwrap().elements[index].pinned_distance, None);
    let repin = inverse_nest2d_mutation(&moved_after, unpin).unwrap();
    let mut changed_again = unpinned.clone(); changed_again.rules.linear.as_mut().unwrap().curve[1][1] = 2.0;
    let Nest2dMutation::SetLinearPins(repin) = &repin[0] else { panic!("expected compact inverse") };
    assert!(repin.successor::<Nest2dMutation>(&changed_again).is_err());
}

#[test]
fn compact_curve_edits_guard_geometry_preserve_inventory_and_undo_exactly() {
    use crate::schema::mutations::change_linear::{LinearCurveEdit, SetLinearCurve};
    let law: serde_json::Value = serde_json::from_str(include_str!("curve-edit.json")).unwrap();
    let mut base = plan(law["inventoryRows"].as_u64().unwrap() as u32);
    base.rules.linear.as_mut().unwrap().curve = serde_json::from_value(law["curve"].clone()).unwrap();
    let point = |value: &serde_json::Value| serde_json::from_value::<[f64; 2]>(value.clone()).unwrap();
    let edits = [
        LinearCurveEdit::Vertex { index: law["vertexIndex"].as_u64().unwrap() as u32, replacement: point(&law["vertexReplacement"]) },
        LinearCurveEdit::Translate { delta: point(&law["delta"]), corrections: Vec::new() },
        LinearCurveEdit::Replace { points: serde_json::from_value(law["replacement"].clone()).unwrap() },
    ];
    for edit in edits {
        let leaf = SetLinearCurve { expected_curve: crate::schema::snapshot::linear_curve_identity(&base.rules.linear.as_ref().unwrap().curve), edit };
        let op = Nest2dMutation::SetLinearCurve(leaf.clone());
        let mut peer = base.clone(); peer.rules.linear.as_mut().unwrap().elements[2].end[0] = 2.0;
        let after = apply(&peer, &op);
        assert_eq!(after.rules.linear.as_ref().unwrap().elements, peer.rules.linear.as_ref().unwrap().elements);
        assert_eq!(leaf.plan_after(peer.rules.linear.as_ref().unwrap()).as_ref(), after.rules.linear.as_ref());
        let inverse = inverse_nest2d_mutation(&peer, &op).unwrap(); assert_eq!(inverse.len(), 1);
        let limit = law["wireLimit"].as_u64().unwrap() as usize;
        assert!(wire(&op).len() < limit); assert!(wire(&inverse[0]).len() < limit);
        let restored = apply(&after, &inverse[0]);
        for (old, new) in peer.rules.linear.as_ref().unwrap().curve.iter().flatten().zip(restored.rules.linear.as_ref().unwrap().curve.iter().flatten()) { assert_eq!(old.to_bits(), new.to_bits()); }
        assert_eq!(restored, peer); assert_eq!(apply(&restored, &op), after);
        let encoded = wire(&op); assert_eq!(crate::standards::v1::subsets::any::io::binary::mutations::decode_op(&encoded).unwrap(), op);
        let text = crate::standards::v1::subsets::any::io::text::mutations::print_op(&op); assert_eq!(crate::standards::v1::subsets::any::io::text::mutations::parse_op(&text).unwrap(), op);
        let mut stale = peer.clone(); stale.rules.linear.as_mut().unwrap().curve[0][1] += 1.0;
        assert!(leaf.successor::<Nest2dMutation>(&stale).is_err());
        assert!(leaf.plan_after(stale.rules.linear.as_ref().unwrap()).is_none());
    }
}

#[test]
fn compact_curve_settings_preserve_peer_fields_and_roundtrip() {
    use crate::schema::mutations::change_linear::{LinearSettingEdit, SetLinearSettings};
    use crate::schema::snapshot::Nest2dLinearPriority;
    let law: serde_json::Value = serde_json::from_str(include_str!("curve-settings.json")).unwrap();
    let base = plan(law["inventoryRows"].as_u64().unwrap() as u32);
    let edits = [
        LinearSettingEdit::Gap { expected: law["expectedGap"].as_f64().unwrap(), replacement: law["replacementGap"].as_f64().unwrap() },
        LinearSettingEdit::Priority { expected: Nest2dLinearPriority::Input, replacement: Nest2dLinearPriority::LongestFirst },
    ];
    for (index, edit) in edits.into_iter().enumerate() {
        let leaf = SetLinearSettings { edit }; let op = Nest2dMutation::SetLinearSettings(leaf.clone());
        let mut peer = base.clone();
        if index == 0 { peer.rules.linear.as_mut().unwrap().priority = Nest2dLinearPriority::ShortestFirst; } else { peer.rules.linear.as_mut().unwrap().gap = law["peerGap"].as_f64().unwrap(); }
        let after = apply(&peer, &op); assert_eq!(after.rules.linear.as_ref().unwrap().elements, peer.rules.linear.as_ref().unwrap().elements);
        assert_eq!(leaf.plan_after(peer.rules.linear.as_ref().unwrap()).as_ref(), after.rules.linear.as_ref());
        let inverse = inverse_nest2d_mutation(&peer, &op).unwrap(); assert_eq!(inverse.len(), 1); assert_eq!(apply(&after, &inverse[0]), peer);
        let limit = law["wireLimit"].as_u64().unwrap() as usize; assert!(wire(&op).len() < limit); assert!(wire(&inverse[0]).len() < limit);
        let binary = wire(&op); assert_eq!(crate::standards::v1::subsets::any::io::binary::mutations::decode_op(&binary).unwrap(), op);
        let text = crate::standards::v1::subsets::any::io::text::mutations::print_op(&op); assert_eq!(crate::standards::v1::subsets::any::io::text::mutations::parse_op(&text).unwrap(), op);
        assert!(leaf.successor::<Nest2dMutation>(&after).is_err());
    }
}

#[test]
fn compact_curve_group_geometry_preserves_unrelated_changes_and_exact_inverse() {
    use crate::schema::mutations::change_linear::{LinearGroupAxis, SetLinearGroupGeometry};
    let law: serde_json::Value = serde_json::from_str(include_str!("curve-group.json")).unwrap();
    let mut base = plan(law["largeRows"].as_u64().unwrap() as u32);
    base.rules.linear.as_mut().unwrap().elements.push(Nest2dLinearElement { part_id: "other".into(), copy: 0, start: [0.0,0.0], end: [9.0,0.0], pinned_distance: None });
    let leaf = SetLinearGroupGeometry::from_snapshot(&base, "beam".into(), LinearGroupAxis::EndX, law["replacement"].as_f64().unwrap()).unwrap().unwrap();
    assert_eq!(leaf.runs.len(), 1);
    let op = Nest2dMutation::SetLinearGroupGeometry(leaf.clone());
    let mut peer = base.clone(); peer.rules.linear.as_mut().unwrap().elements[2].start[1] = 0.5;
    peer.rules.linear.as_mut().unwrap().elements.last_mut().unwrap().end[0] = 8.0;
    let after = apply(&peer, &op);
    assert_eq!(after.rules.linear.as_ref().unwrap().elements[2].start[1], 0.5);
    assert_eq!(after.rules.linear.as_ref().unwrap().elements.last().unwrap().end[0], 8.0);
    assert_eq!(leaf.plan_after(peer.rules.linear.as_ref().unwrap()).as_ref(), after.rules.linear.as_ref());
    let inverse = inverse_nest2d_mutation(&peer, &op).unwrap(); assert_eq!(inverse.len(),1);
    let limit = law["wireLimit"].as_u64().unwrap() as usize; assert!(wire(&op).len() < limit); assert!(wire(&inverse[0]).len() < limit);
    assert_eq!(apply(&after, &inverse[0]), peer);
    let bytes = wire(&op); assert_eq!(crate::standards::v1::subsets::any::io::binary::mutations::decode_op(&bytes).unwrap(), op);
    let text = crate::standards::v1::subsets::any::io::text::mutations::print_op(&op); assert_eq!(crate::standards::v1::subsets::any::io::text::mutations::parse_op(&text).unwrap(), op);
    let mut stale = peer.clone(); stale.rules.linear.as_mut().unwrap().elements[0].end[0] += 1.0; assert!(leaf.successor::<Nest2dMutation>(&stale).is_err());
    let mut small = plan(0); small.rules.linear.as_mut().unwrap().elements = law["rows"].as_array().unwrap().iter().map(|row| Nest2dLinearElement { part_id: row["id"].as_str().unwrap().into(), copy: row["copy"].as_u64().unwrap() as u32, start: [0.0,0.0], end: [row["value"].as_f64().unwrap(),0.0], pinned_distance: None }).collect();
    let change = SetLinearGroupGeometry::from_snapshot(&small, "beam".into(), LinearGroupAxis::EndX, law["replacement"].as_f64().unwrap()).unwrap().unwrap();
    let operation = Nest2dMutation::SetLinearGroupGeometry(change); let result = apply(&small, &operation); let inverse = inverse_nest2d_mutation(&small, &operation).unwrap();
    assert_eq!(apply(&result, &inverse[0]), small);
}
