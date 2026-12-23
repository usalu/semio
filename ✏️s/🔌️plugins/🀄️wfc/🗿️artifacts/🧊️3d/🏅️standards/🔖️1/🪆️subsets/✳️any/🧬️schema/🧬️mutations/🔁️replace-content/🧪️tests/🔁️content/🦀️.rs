use crate::mutations::{replace_content, Wfc3dMutation};
use crate::schema::snapshot::{Slot3d, Wfc3dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::replace_content::Wfc3dContent;
use protocol::{ColdMutation, OpBinary};

#[test]
fn replacing_the_largest_document_is_one_small_operation_with_one_exact_undo() {
    let next: Wfc3dSnapshot = crate::examples::two_room_corridor::snapshot();
    let mut base = next.clone();
    let slot = base.slots[0].clone();
    base.slots = (0..65536).map(|index| Slot3d { id: format!("slot-{index:05}"), ..slot.clone() }).collect();
    base.edges.clear();
    let operation: Wfc3dMutation = replace_content(Wfc3dContent::of(&next));
    assert!(operation.encode_op().expect("encodes").len() <= 258_048);
    let inverse = <Wfc3dMutation as ColdMutation<Wfc3dSnapshot>>::inverse(&operation, &base).expect("inverse");
    assert_eq!(inverse.len(), 1);
    let replaced = vcs::apply_mutation(&base, &operation).expect("applies").0;
    assert!(Wfc3dContent::of(&next).is_held_by(&replaced));
    assert_eq!(vcs::apply_mutation(&replaced, &inverse[0]).expect("undoes").0, base);
}
