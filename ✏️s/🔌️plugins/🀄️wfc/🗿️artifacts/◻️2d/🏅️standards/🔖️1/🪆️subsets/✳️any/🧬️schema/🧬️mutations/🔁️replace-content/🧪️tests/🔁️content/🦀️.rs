use crate::mutations::{replace_content, Wfc2dMutation};
use crate::schema::snapshot::{Wfc2dSlot, Wfc2dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::replace_content::Wfc2dContent;
use protocol::{ColdMutation, Mutation, OpBinary};

#[test]
fn loading_over_the_largest_document_is_one_small_operation_that_undoes_and_redoes_exactly() {
    let next = Wfc2dContent::of(&crate::examples::hex_ring::document());
    let mut base: Wfc2dSnapshot = crate::examples::two_room_corridor::document();
    let slot = base.slots[0].clone();
    base.slots = (0..65536).map(|index| Wfc2dSlot { id: format!("slot-{index:05}"), ..slot.clone() }).collect();
    base.edges.clear();
    let operation: Wfc2dMutation = replace_content(next.clone());
    assert!(operation.encode_op().expect("encodes").len() <= 258_048);
    assert_eq!(<Wfc2dMutation as Mutation<Wfc2dSnapshot>>::inverse_rows(&operation), 1);
    let undo = <Wfc2dMutation as ColdMutation<Wfc2dSnapshot>>::inverse(&operation, &base).expect("inverse");
    assert_eq!(undo.len(), 1);
    let loaded = vcs::apply_mutation(&base, &operation).expect("loads").0;
    assert!(next.is_held_by(&loaded));
    let undone = vcs::apply_mutation(&loaded, &undo[0]).expect("undoes").0;
    assert_eq!(undone, base);
    assert_eq!(vcs::apply_mutation(&undone, &operation).expect("redoes").0, loaded);
}

#[test]
fn every_example_is_loadable_content() {
    let mut document = crate::examples::two_room_corridor::document();
    for next in crate::examples::documents() {
        let content = Wfc2dContent::of(&next);
        if !content.is_held_by(&document) {
            document = vcs::apply_mutation(&document, &replace_content(content.clone())).expect("loads").0;
        }
        assert!(content.is_held_by(&document));
    }
}
