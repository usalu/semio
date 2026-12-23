use crate::mutations::{delete_tile, inverse_wfc2d_mutation, Wfc2dMutation};
use crate::schema::snapshot::{Wfc2dSlot, Wfc2dSnapshot};
use protocol::{Mutation, OpBinary};

fn applied(document: &Wfc2dSnapshot, operation: &Wfc2dMutation) -> Wfc2dSnapshot {
    vcs::apply_mutation(document, operation).expect("applies").0
}

#[test]
fn deleting_a_tile_used_everywhere_undoes_and_redoes_exactly_in_a_few_rows() {
    let mut base = crate::examples::two_room_corridor::document();
    let slot = base.slots[0].clone();
    let mut allowed: Vec<String> = base.tiles.iter().take(2).map(|tile| tile.id.clone()).collect();
    allowed.sort();
    let used = allowed[0].clone();
    base.slots = (0..20_000).map(|index| Wfc2dSlot { id: format!("slot-{index:05}"), pinned_tile_id: (index % 2 == 0).then(|| used.clone()), allowed_tile_ids: allowed.clone(), ..slot.clone() }).collect();
    base.edges.clear();
    let operation: Wfc2dMutation = delete_tile(used);
    let undo = inverse_wfc2d_mutation(&base, &operation).expect("inverse");
    assert!(undo.len() <= 3 + base.rules.len(), "one tile, its rules and one packed row per kind");
    assert!(undo.iter().all(|step| step.encode_op().expect("encodes").len() <= 258_048));
    let deleted = applied(&base, &operation);
    let undone = undo.iter().rev().fold(deleted.clone(), |document, step| applied(&document, step));
    assert_eq!(undone, base);
    assert_eq!(applied(&undone, &operation), deleted);
    assert!(undo.iter().any(|step| <Wfc2dMutation as Mutation<Wfc2dSnapshot>>::descriptor(step).semantic_kind == "set-slot-restrictions"));
}

#[test]
fn an_undo_after_a_second_user_deleted_one_affected_slot_restores_all_others_and_counts_the_skipped_one() {
    let mut base = crate::examples::two_room_corridor::document();
    let slot = base.slots[0].clone();
    let mut allowed: Vec<String> = base.tiles.iter().take(2).map(|tile| tile.id.clone()).collect();
    allowed.sort();
    let used = allowed[0].clone();
    base.slots = (0..40).map(|index| Wfc2dSlot { id: format!("slot-{index:02}"), pinned_tile_id: (index % 2 == 0).then(|| used.clone()), allowed_tile_ids: allowed.clone(), ..slot.clone() }).collect();
    base.edges.clear();
    let operation: Wfc2dMutation = delete_tile(used);
    let undo = inverse_wfc2d_mutation(&base, &operation).expect("inverse");
    let mut document = applied(&base, &operation);
    document.slots.retain(|slot| slot.id != "slot-00");
    let mut warnings = Vec::new();
    for step in undo.iter().rev() {
        let outcome = <Wfc2dMutation as protocol::ColdMutation<Wfc2dSnapshot>>::diff(step, &document);
        warnings.extend(outcome.messages().iter().map(|message| message.code.0.clone()));
        document = applied(&document, step);
    }
    let mut expected = base.clone();
    expected.slots.retain(|slot| slot.id != "slot-00");
    assert_eq!(document, expected);
    assert_eq!(warnings, vec!["mutation.partial".to_string(); 2]);
}
