//! 🧪️ Actual compound leaves retain the preimage across denial and cancelled prefixes.
use super::*;
use protocol::{RetainedMutationAdvance, RetainedMutationCloseContext, RetainedMutationDecision, RetainedMutationLeaf, RetainedMutationLeafPreparation};
use semio_framework_value::{DslValue, ToValue};
#[path = "../../../../../📸️snapshot/🧳️state/🧪️tests/🧰️helpers/🦀️.rs"]
mod helpers;
use helpers::{central_fragment, denied_axes, drain, grant, observe, project_post, receive, source};

#[derive(Debug, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[value(tag = "mutation", rename_all = "camelCase")]
enum Operation { ReplaceSurfaceWithApertures(ReplaceSurfaceWithApertures) }
impl From<ReplaceSurfaceWithApertures> for Operation { fn from(value: ReplaceSurfaceWithApertures) -> Self { Self::ReplaceSurfaceWithApertures(value) } }
impl protocol::Mutation<EnergyModelSnapshot> for Operation {
    type Diff = EnergyModelDiff;
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[];
    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor { panic!("the fixture invokes the retained compound leaf directly") }
}

fn ring(x: f64) -> serde_json::Value { serde_json::json!([[x, 0.0, 0.0], [x, 2.0, 0.0], [x, 2.0, 2.0], [x, 0.0, 2.0]]) }
fn fixture() -> serde_json::Value {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../📸️snapshot/🧬️original/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let mut document = law["document"].clone();
    document["model"] = helpers::corpus()["model"].clone();
    document["model"]["surfaces"] = serde_json::json!([{ "id": 1, "name": "wall", "zone_id": 1, "class": "ExteriorWall", "vertices_m": ring(0.0), "construction_id": 1, "outside_boundary_condition": "OutdoorAir", "sun_exposed": true, "wind_exposed": true, "multiplier": 1 }]);
    let window = |id| serde_json::json!({ "id": id, "name": "window", "surface_id": 1, "u_value_w_m2k": 1.0, "shgc": 0.5, "vlt": 0.5, "area_m2": 1.0, "height_m": 1.0, "sill_height_m": 0.0, "frame_conductance_w_k": 0.0, "divider_conductance_w_k": 0.0, "overhang_depth_m": 0.0, "overhang_offset_m": 0.0, "fin_depth_m": 0.0, "fin_offset_m": 0.0, "glazing_construction_id": null, "vertices_m": ring(0.0) });
    document["model"]["fenestrations"] = serde_json::json!([window(2), window(3)]);
    document
}

fn run(payload: serde_json::Value, expected: &str, cut: Option<usize>) {
    let body = 4096;
    let original = source(receive::<EnergyModelSnapshot>(&fixture()));
    let input = source(receive::<ReplaceSurfaceWithApertures>(&payload));
    let factory = semio_framework_value::factory::OwnedValueRetirementFactory::<Operation>::default();
    let context = RetainedMutationCloseContext { mutations: &factory };
    let mut owner = <ReplaceSurfaceWithApertures as RetainedMutationLeaf<EnergyModelSnapshot, Operation>>::Preparation::new();
    let mut ready = false;
    for turn in 0..cut.unwrap_or(100000) {
        let demand = owner.decision_demand(input.borrow(), original.borrow(), body).unwrap();
        let funded = grant(demand);
        for denied in denied_axes(funded, demand) {
            let (step, heap) = observe(|| owner.decide(input.borrow(), original.borrow(), body, denied).unwrap());
            assert_eq!(step.progress(), RetainedCloneProgress::default());
            assert_eq!(heap, (0, 0));
            assert_eq!(owner.decision_demand(input.borrow(), original.borrow(), body).unwrap(), demand);
        }
        let (step, heap) = observe(|| owner.decide(input.borrow(), original.borrow(), body, funded).unwrap());
        assert_eq!(heap, (step.progress().retained_capacity_bytes, step.progress().released_bytes));
        if matches!(step, RetainedMutationAdvance::Ready(_)) { ready = true; break; }
        assert!(turn < 99999, "compound decision stalled");
    }
    let mut retained_diff = None;
    let mut retained_inverse = None;
    if cut.is_none() {
        assert!(ready);
        match owner.take_decision() {
            RetainedMutationDecision::Refused(messages) => { assert_eq!(expected, "invalid"); assert_eq!(messages.len(), 1); drain(messages); },
            RetainedMutationDecision::Admitted(value, messages) => {
                assert_ne!(expected, "invalid");
                if expected == "no-op" { assert_eq!(messages.len(), 1); assert_eq!(messages[0].code.0.as_str(), "mutation.no-op"); } else { assert!(messages.is_empty()); }
                drain(messages);
                let value = source(value);
                for turn in 0..100000 {
                    let demand = owner.inverse_demand(input.borrow(), original.borrow(), value.borrow(), body).unwrap();
                    let funded = grant(demand);
                    for denied in denied_axes(funded, demand) { let (step, heap) = observe(|| owner.inverse(input.borrow(), original.borrow(), value.borrow(), body, denied).unwrap()); assert_eq!(step.progress(), RetainedCloneProgress::default()); assert_eq!(heap, (0, 0)); }
                    let (step, heap) = observe(|| owner.inverse(input.borrow(), original.borrow(), value.borrow(), body, funded).unwrap());
                    assert_eq!(heap, (step.progress().retained_capacity_bytes, step.progress().released_bytes));
                    if matches!(step, RetainedMutationAdvance::Ready(_)) { break; }
                    assert!(turn < 99999, "compound inverse stalled");
                }
                let inverse = owner.take_inverse();
                if expected == "changed" {
                    assert_eq!(inverse.len(), 1);
                    let encoded: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&inverse[0].to_value())).unwrap();
                    assert_eq!(encoded["newVerticesM"], ring(0.0));
                    assert_eq!(encoded["apertures"][0]["id"], 2);
                    assert_eq!(encoded["apertures"][1]["id"], 3);
                    assert_eq!(encoded["apertures"][0]["newVerticesM"], ring(0.0));
                    assert_eq!(encoded["apertures"][1]["newVerticesM"], ring(0.0));
                    let mut post = project_post(original.borrow());
                    assert!(central_fragment(&value, original.borrow(), &mut post));
                    assert_eq!(post.model.geometry.get().surfaces.get(0).unwrap().vertices_m.get()[0][0], 1.0);
                    assert_eq!(post.model.geometry.get().fenestrations.get(0).unwrap().vertices_m.get()[0][0], 1.0);
                    assert_eq!(post.model.geometry.get().fenestrations.get(1).unwrap().vertices_m.get()[0][0], 1.0);
                    let changed = source(post.into_inner());
                    let Operation::ReplaceSurfaceWithApertures(previous) = &inverse[0];
                    let previous = source(previous.clone());
                    let mut undo = <ReplaceSurfaceWithApertures as RetainedMutationLeaf<EnergyModelSnapshot, Operation>>::Preparation::new();
                    let mut undo_ready = false;
                    for turn in 0..100000 {
                        let demand = undo.decision_demand(previous.borrow(), changed.borrow(), body).unwrap();
                        let (step, heap) = observe(|| undo.decide(previous.borrow(), changed.borrow(), body, grant(demand)).unwrap());
                        assert_eq!(heap, (step.progress().retained_capacity_bytes, step.progress().released_bytes));
                        if matches!(step, RetainedMutationAdvance::Ready(_)) { undo_ready = true; break; }
                        assert!(turn < 99999, "compound undo decision stalled");
                    }
                    assert!(undo_ready);
                    let RetainedMutationDecision::Admitted(undo_diff, messages) = undo.take_decision() else { panic!("the exact inverse must be admitted") };
                    assert!(messages.is_empty()); drain(messages);
                    let undo_diff = source(undo_diff);
                    let mut restored = project_post(changed.borrow());
                    assert!(central_fragment(&undo_diff, changed.borrow(), &mut restored));
                    assert_eq!(&*restored, original.borrow().get());
                    drain(restored.into_inner());
                    undo.begin_close();
                    for turn in 0..100000 {
                        if undo.terminal_is_empty() { break; }
                        let demand = undo.close_demand(context, body).unwrap();
                        let (step, heap) = observe(|| undo.close_step(context, grant(demand)).unwrap());
                        assert_eq!(heap, (step.progress().retained_capacity_bytes, step.progress().released_bytes));
                        assert!(turn < 99999, "compound undo close stalled");
                    }
                    assert!(undo.terminal_is_empty()); drop(undo);
                    drain(undo_diff); drain(previous); drain(changed);
                } else { assert!(inverse.is_empty()); }
                retained_inverse = Some(inverse); retained_diff = Some(value);
            },
        }
    }
    owner.begin_close();
    for turn in 0..100000 {
        if owner.terminal_is_empty() { break; }
        let demand = owner.close_demand(context, body).unwrap();
        let funded = grant(demand);
        for denied in denied_axes(funded, demand) { let (step, heap) = observe(|| owner.close_step(context, denied).unwrap()); assert_eq!(step.progress(), RetainedCloneProgress::default()); assert_eq!(heap, (0, 0)); }
        let (step, heap) = observe(|| owner.close_step(context, funded).unwrap());
        assert_eq!(heap, (step.progress().retained_capacity_bytes, step.progress().released_bytes));
        assert!(turn < 99999, "compound close stalled");
    }
    assert!(owner.terminal_is_empty());
    drop(owner);
    if let Some(value) = retained_inverse { drain(value); }
    if let Some(value) = retained_diff { drain(value); }
    drain(input); drain(original);
}

#[test]
fn atomic_compound_leaf_restores_sorted_preimage_and_denies_every_unfunded_turn() {
    let changed = serde_json::json!({"id": 1, "newVerticesM": ring(1.0), "apertures": [{"id": 3, "newVerticesM": ring(1.0)}, {"id": 2, "newVerticesM": ring(1.0)}]});
    for cut in [Some(0), Some(1), Some(5), Some(20), Some(50), Some(100), None] { run(changed.clone(), "changed", cut); }
    let unchanged = serde_json::json!({"id": 1, "newVerticesM": ring(0.0), "apertures": [{"id": 2, "newVerticesM": ring(0.0)}]});
    run(unchanged, "no-op", None);
    let invalid = serde_json::json!({"id": 1, "newVerticesM": ring(1.0), "apertures": [{"id": 3, "newVerticesM": ring(1.0)}]});
    run(invalid, "invalid", None);
}
