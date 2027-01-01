use crate::{apply_puzzle5d_mutation, Puzzle5dMutation, Puzzle5dSnapshot};
use crate::standards::v1::subsets::any::schema::diff::Puzzle5dDiff;
use crate::standards::v1::subsets::any::schema::mutations::{inverse_puzzle5d_mutation, select_part_3d_representation};
use semio_framework_test_fixtures::fixture_text;

#[test]
fn catalog_representation_selection_roundtrips_and_matches_the_sparse_fixture() {
    use protocol::{OpBinary, OpText};
    use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
    let before: Puzzle5dSnapshot = from_json_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎯select-part3d-representation/🎯️selects-alternate/📸️snapshot/⬅️before/🔣️.json"), JsonMemberPolicy::Reject).expect("valid representation fixture");
    let after: Puzzle5dSnapshot = from_json_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎯select-part3d-representation/🎯️selects-alternate/📸️snapshot/➡️after/🔣️.json"), JsonMemberPolicy::Reject).expect("valid representation fixture");
    let event: Puzzle5dMutation = from_json_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎯select-part3d-representation/🎯️selects-alternate/🦠️mutation/🔣️.json"), JsonMemberPolicy::Reject).expect("valid representation fixture");
    let expected_diff: Puzzle5dDiff = from_json_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎯select-part3d-representation/🎯️selects-alternate/🔺️diff/🔣️.json"), JsonMemberPolicy::Reject).expect("valid representation fixture");
    assert_eq!(Puzzle5dMutation::parse_op(&event.print_op()).expect("representation text roundtrip"), event);
    assert_eq!(Puzzle5dMutation::decode_op(&event.encode_op().expect("representation binary output")).expect("representation binary roundtrip"), event);
    let diff = protocol::ColdMutation::diff(&event, &before);
    assert_eq!(diff.diff(), &expected_diff);
    let mut actual = before.clone();
    apply_puzzle5d_mutation(&mut actual, &event).expect("representation selection applied");
    assert_eq!(actual, after);
    for inverse in inverse_puzzle5d_mutation(&before, &event).expect("selection inverse").iter().rev() {
        apply_puzzle5d_mutation(&mut actual, inverse).expect("undo selection");
    }
    assert_eq!(actual, before);
    let default = select_part_3d_representation("part-a".into(), None);
    assert_eq!(Puzzle5dMutation::parse_op(&default.print_op()).expect("default text roundtrip"), default);
    apply_puzzle5d_mutation(&mut actual, &default).expect("reset to the catalog default");
    assert_eq!(actual.parts.iter().find(|part| part.id == "part-a").unwrap().part_3d.representation_id, None);
}
