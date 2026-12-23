use protocol::{ColdMutation as _, ColdMutationDiff as _, ColdDiffAlgebra as _};
use semio_s_artifact_layout_layout_mutations_frames::create_layer::CreateLayer;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use protocol::{ColdMutation, Mutation, MutationDiff};

#[test]
fn create_layer_appends_an_empty_layer_and_inverse_removes_it() {
    let base = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mutation = LayoutMutation::CreateLayer(CreateLayer { page_id: "page-1".into(), id: "layer-2".into(), name: "Notes".into(), index: None });
    let next = protocol::apply_diff_cold(mutation.diff(&base).diff(), &base).expect("layer");
    assert_eq!(next.pages[0].layers.last().unwrap().name, "Notes");
    let restored = protocol::apply_diff_cold(mutation.inverse(&base).expect("valid retained mutation inverse fixture")[0].diff(&next).diff(), &next).expect("inverse");
    assert_eq!(restored.pages[0].layers.len(), 1);
}
