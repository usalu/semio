use super::*;
#[path = "../../../🧳️native-lifecycle/🌱️construction/🧪️tests/🧰️leaf/🦀️.rs"]
mod laws;
use crate::snapshot::original::EnergyModelSnapshot;

#[derive(Debug, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
enum Operation { Delete(DeleteDoor), Create(crate::CreateDoor) }

impl From<DeleteDoor> for Operation { fn from(value: DeleteDoor) -> Self { Self::Delete(value) } }
impl From<crate::CreateDoor> for Operation { fn from(value: crate::CreateDoor) -> Self { Self::Create(value) } }

impl protocol::Mutation<EnergyModelSnapshot> for Operation {
    type Diff = crate::diff::original::EnergyModelDiff;
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[<DeleteDoor as protocol::MutationLeaf>::DESCRIPTOR, <crate::CreateDoor as protocol::MutationLeaf>::DESCRIPTOR];
    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor {
        match self {
            Self::Delete(_) => &<DeleteDoor as protocol::MutationLeaf>::DESCRIPTOR,
            Self::Create(_) => &<crate::CreateDoor as protocol::MutationLeaf>::DESCRIPTOR,
        }
    }
}

#[test]
fn deletion_preserves_authored_geometry_order_and_all_cancelled_children() {
    laws::run::<DeleteDoor, Operation>(
        include_str!("🧫️fixtures/doors.json"),
        |post| {
            let doors = &post.model.geometry.get().doors;
            (0..doors.len()).map(|index| doors.get(index).unwrap().id.0).collect()
        },
        |operation| match operation {
            Operation::Create(door) => door.id.0,
            _ => panic!("a removed door must restore its exact typed row"),
        },
    );
}

#[test]
fn deletion_validates_the_surviving_implicit_opening_bays() {
    laws::run::<DeleteDoor, Operation>(
        include_str!("🧫️fixtures/bays.json"),
        |post| {
            let doors = &post.model.geometry.get().doors;
            (0..doors.len()).map(|index| doors.get(index).unwrap().id.0).collect()
        },
        |operation| match operation {
            Operation::Create(door) => door.id.0,
            _ => panic!("a removed door must restore its exact typed row"),
        },
    );
}

#[path = "../../../../📸️snapshot/🧳️state/🧪️tests/🧰️helpers/🦀️.rs"]
mod round_trip_helpers;

fn apply_round_trip_leaf<L>(input: L, original: semio_framework_value::retained_clone::RetainedCloneRef<'_, EnergyModelSnapshot>) -> (Box<EnergyModelSnapshot>, Vec<Operation>)
where L: protocol::RetainedMutationLeaf<EnergyModelSnapshot, Operation> + semio_framework_value::retirement::RetireOwned + Send + Sync + 'static {
    use protocol::{RetainedMutationAdvance, RetainedMutationCloseContext, RetainedMutationDecision, RetainedMutationLeafPreparation};
    use round_trip_helpers::{central_fragment, drain, grant, observe, project_record, source};
    let payload = source(input);
    let mut owner = <L as protocol::RetainedMutationLeaf<EnergyModelSnapshot, Operation>>::Preparation::new();
    let mut ready = false;
    for _ in 0..100_000 {
        let g = grant(owner.decision_demand(payload.borrow(), original, 4096).unwrap());
        let (step, heap) = observe(|| owner.decide(payload.borrow(), original, 4096, g).unwrap());
        assert_eq!(heap, (step.progress().retained_capacity_bytes, step.progress().released_bytes));
        if matches!(step, RetainedMutationAdvance::Ready(_)) { ready = true; break; }
    }
    assert!(ready);
    let diff = match owner.take_decision() {
        RetainedMutationDecision::Admitted(diff, messages) => { assert!(messages.is_empty()); source(diff) }
        RetainedMutationDecision::Refused(_) => panic!("a round-trip leaf must admit its inverse"),
    };
    let mut post = project_record(original);
    assert!(central_fragment(&diff, original, &mut post));
    let mut inverse_ready = false;
    for _ in 0..100_000 {
        let g = grant(owner.inverse_demand(payload.borrow(), original, diff.borrow(), 4096).unwrap());
        let (step, heap) = observe(|| owner.inverse(payload.borrow(), original, diff.borrow(), 4096, g).unwrap());
        assert_eq!(heap, (step.progress().retained_capacity_bytes, step.progress().released_bytes));
        if matches!(step, RetainedMutationAdvance::Ready(_)) { inverse_ready = true; break; }
    }
    assert!(inverse_ready);
    let inverse = owner.take_inverse();
    let factory = semio_framework_value::factory::OwnedValueRetirementFactory::<Operation>::default();
    let context = RetainedMutationCloseContext { mutations: &factory };
    owner.begin_close();
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        let g = grant(owner.close_demand(context, 4096).unwrap());
        let (step, heap) = observe(|| owner.close_step(context, g).unwrap());
        assert_eq!(heap, (step.progress().retained_capacity_bytes, step.progress().released_bytes));
    }
    assert!(owner.terminal_is_empty());
    drain(diff); drain(payload);
    (post, inverse)
}

#[test]
fn deletion_and_creation_apply_their_exact_inverses_on_real_post_snapshots() {
    use round_trip_helpers::{corpus, drain, receive_with_ownership, source};
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/bays.json")).unwrap();
    let mut document: serde_json::Value = serde_json::from_str(include_str!("../../../../📸️snapshot/🧬️original/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    document = document["document"].take(); document["model"] = corpus()["model"].clone();
    for (key, value) in law["model"].as_object().unwrap() { document["model"][key] = value.clone(); }
    document["model"]["doors"] = law["existingRows"].clone();
    let original = source(receive_with_ownership::<EnergyModelSnapshot>(&document, 1 << 24));
    let (deleted, mut undo) = apply_round_trip_leaf(DeleteDoor { id: crate::model::EntityId(9) }, original.borrow());
    let recreate = match undo.pop().expect("typed recreation") { Operation::Create(value) => value, _ => panic!("expected creation inverse") };
    drain(undo);
    let deleted_source = source(*deleted);
    let (restored, mut redo) = apply_round_trip_leaf(recreate, deleted_source.borrow());
    let original_ref = original.borrow();
    let before = &original_ref.get().model.geometry.get().doors;
    let after = &restored.model.geometry.get().doors;
    assert_eq!(before.len(), after.len());
    for index in 0..before.len() {
        let a = before.get(index).unwrap(); let b = after.get(index).unwrap();
        assert_eq!((a.id, a.surface_id, a.construction_id, a.area_m2, a.height_m, a.sill_height_m), (b.id, b.surface_id, b.construction_id, b.area_m2, b.height_m, b.sill_height_m));
        assert_eq!(a.name.get(), b.name.get()); assert_eq!(a.vertices_m.get(), b.vertices_m.get());
    }
    let remove = match redo.pop().expect("typed removal") { Operation::Delete(value) => value, _ => panic!("expected deletion inverse") };
    drain(redo);
    let restored_source = source(*restored);
    let (deleted_again, last_inverse) = apply_round_trip_leaf(remove, restored_source.borrow());
    let deleted_ref = deleted_source.borrow();
    let a = &deleted_ref.get().model.geometry.get().doors;
    let b = &deleted_again.model.geometry.get().doors;
    assert_eq!(a.len(), b.len());
    for index in 0..a.len() { assert_eq!(a.get(index).unwrap().id, b.get(index).unwrap().id); }
    drain(last_inverse); drain(deleted_again); drain(restored_source); drain(deleted_source); drain(original);
}

#[test]
fn deletion_refuses_an_original_bay_state_that_its_inverse_cannot_restore() {
    laws::run::<DeleteDoor, Operation>(
        include_str!("🧫️fixtures/original-bays.json"),
        |post| {
            let doors = &post.model.geometry.get().doors;
            (0..doors.len()).map(|index| doors.get(index).unwrap().id.0).collect()
        },
        |operation| match operation {
            Operation::Create(door) => door.id.0,
            _ => panic!("a removed door must restore its exact typed row"),
        },
    );
}

#[test]
fn deletion_refuses_rows_whose_exact_inverse_cannot_be_recreated() {
    for fixture in [include_str!("🧫️fixtures/invalid-name.json"), include_str!("🧫️fixtures/invalid-construction.json")] {
        laws::run::<DeleteDoor, Operation>(
            fixture,
            |post| {
                let doors = &post.model.geometry.get().doors;
                (0..doors.len()).map(|index| doors.get(index).unwrap().id.0).collect()
            },
            |operation| match operation {
                Operation::Create(door) => door.id.0,
                _ => panic!("a removed door must restore its exact typed row"),
            },
        );
    }
}

#[test]
fn deletion_refuses_original_geometry_that_its_typed_inverse_would_reject() {
    for fixture in [
        include_str!("🧫️fixtures/invalid-identity.json"),
        include_str!("🧫️fixtures/invalid-area.json"),
        include_str!("🧫️fixtures/invalid-polygon.json"),
        include_str!("🧫️fixtures/invalid-overlap.json"),
        include_str!("🧫️fixtures/invalid-interzone.json"),
    ] {
        laws::run::<DeleteDoor, Operation>(
            fixture,
            |post| {
                let doors = &post.model.geometry.get().doors;
                (0..doors.len()).map(|index| doors.get(index).unwrap().id.0).collect()
            },
            |operation| match operation {
                Operation::Create(door) => door.id.0,
                _ => panic!("a removed door must restore its exact typed row"),
            },
        );
    }
}
