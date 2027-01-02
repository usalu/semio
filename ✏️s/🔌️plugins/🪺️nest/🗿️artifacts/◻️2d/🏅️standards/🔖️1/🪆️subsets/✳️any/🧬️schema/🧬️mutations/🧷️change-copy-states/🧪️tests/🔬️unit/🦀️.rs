//! 🧪️ Guarded copy-state contract.
use super::*;
use crate::schema::mutations::Nest2dMutation;

fn key(copy: u32) -> Nest2dInstanceKey { Nest2dInstanceKey { part_id: "beam".into(), copy } }

fn state(name: &str, copy: u32, template: &Nest2dPlacement) -> CopyState2d {
    match name {
        "waiting" => CopyState2d::Waiting,
        "reserved" => CopyState2d::Reserved,
        value if value.starts_with("placed:") => {
            let mut row = template.clone();
            row.part_id = "beam".into();
            row.copy = copy;
            row.pose.x = if value == "placed:p1" { 1.0 } else { 2.0 };
            CopyState2d::Placed { placement: row }
        }
        _ => panic!("unknown fixture state"),
    }
}

#[test]
fn shared_copy_state_contract_and_exact_inverse() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../🧪️tests/🧫️fixtures/waiting-reservations.json")).unwrap();
    let scene: serde_json::Value = serde_json::from_str(include_str!("../../../../../🖼️scene/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut document: Nest2dSnapshot = semio_framework_pack_json::from_json_str(&scene["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let template = document.placements[0].clone();
        document.parts.truncate(1);
        document.parts[0].id = "beam".into();
        document.parts[0].quantity = case["initial"].as_array().unwrap().len() as u32;
        document.placements.clear();
        document.waiting_reservations.clear();
        for (index, initial) in case["initial"].as_array().unwrap().iter().enumerate() {
            match state(initial.as_str().unwrap(), index as u32, &template) {
                CopyState2d::Placed { placement } => document.placements.push(placement),
                CopyState2d::Reserved => document.waiting_reservations.push(key(index as u32)),
                CopyState2d::Waiting => {}
            }
        }
        for (index, batch) in case["batches"].as_array().unwrap().iter().enumerate() {
            let changes = batch.as_array().unwrap().iter().map(|row| {
                let copy = row["key"]["copy"].as_u64().unwrap() as u32;
                CopyStateChange { key: key(copy), expected: state(row["expected"].as_str().unwrap(), copy, &template), replacement: state(row["next"].as_str().unwrap(), copy, &template) }
            }).collect();
            let change = ChangeCopyStates { changes, part_sources: None, stock_sources: None, packing_source: None };
            let result = change.admit::<Nest2dMutation>(&document);
            let expected = case["accepted"][index].as_bool().unwrap();
            assert_eq!(result.is_ok(), expected, "{}", case["name"]);
            if let Some((keys, inverse)) = result.ok().flatten() {
                let next = protocol::apply_diff_cold(&change.diff_for(&document, &keys), &document).unwrap();
                let (inverse_keys, _) = inverse.admit::<Nest2dMutation>(&next).unwrap().unwrap();
                let restored = protocol::apply_diff_cold(&inverse.diff_for(&next, &inverse_keys), &next).unwrap();
                assert_eq!(restored, document);
                document = next;
            }
        }
        for (index, expected) in case["final"].as_array().unwrap().iter().enumerate() {
            let key = key(index as u32);
            let observed = match document.placements.iter().find(|row| row.key() == key) {
                Some(row) => CopyState2d::Placed { placement: row.clone() },
                None if document.waiting_reservations.contains(&key) => CopyState2d::Reserved,
                None => CopyState2d::Waiting,
            };
            assert_eq!(observed, state(expected.as_str().unwrap(), index as u32, &template), "{}", case["name"]);
        }
    }
}

#[test]
fn stale_direct_diffs_refuse_conflicts_before_any_assignment() {
    let scene: serde_json::Value = serde_json::from_str(include_str!("../../../../../🖼️scene/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let base: Nest2dSnapshot = semio_framework_pack_json::from_json_str(&scene["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let key = Nest2dInstanceKey { part_id: "a".into(), copy: 2 };
    let mut row = base.placements[0].clone();
    row.copy = key.copy;
    let mut placements = base.placements.clone();
    placements.push(row);
    placements.sort_by_key(Nest2dPlacement::key);
    let mut place_diff = Nest2dDiff::copy_states_between(&base, &placements, &base.waiting_reservations);
    let mut changed_rules = base.rules.clone();
    changed_rules.spacing += 1.0;
    place_diff.rules = Some(crate::diff::Nest2dRulesPatch::between(&base.rules, &changed_rules));
    let mut reserved = base.clone();
    reserved.waiting_reservations.push(key.clone());
    let before = reserved.clone();
    assert!(protocol::apply_diff_cold_into(&place_diff, &mut reserved).is_err());
    assert_eq!(reserved, before);

    let reserve_diff = Nest2dDiff::copy_states_between(&base, &base.placements, &[key]);
    let mut placed = base.clone();
    placed.placements = placements;
    let before = placed.clone();
    assert!(protocol::apply_diff_cold_into(&reserve_diff, &mut placed).is_err());
    assert_eq!(placed, before);
}
