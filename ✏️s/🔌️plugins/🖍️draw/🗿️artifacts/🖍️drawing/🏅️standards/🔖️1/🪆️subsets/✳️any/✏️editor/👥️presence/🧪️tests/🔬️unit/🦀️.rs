//! 🧪️ Drawing presence — the sparse `Set` mutation's concrete inverse sums to exactly the negative diff.
use semio_s_artifact_draw_drawing_editor_interaction::presence::{DrawingPresence, DrawingPresenceMutation};
use protocol::os_spr::protocol_laws::{assert_mutation_inverse_sum_law};
use protocol::{ColdMutation, Mutation};

fn peer() -> DrawingPresence {
    DrawingPresence { engagement_input: "Peer layer".into(), camera: store::Viewport2d { x: 2.0, y: 3.0, zoom: 1.25 }, outline: vec![0.0, 0.0, 4.0, 4.0], breaks: Vec::new(), transform: Vec::new() }
}

/// ⚖️ A set of both fields restores both exactly.
#[semio_framework_async_macros::async_test]
async fn setting_both_fields_inverts_to_the_negative_diff() {
    let mutation = DrawingPresenceMutation::Set { engagement_input: "Layer A".into(), camera: store::Viewport2d { x: 9.0, y: -4.0, zoom: 3.0 } };
    assert_mutation_inverse_sum_law(&mutation, &peer()).await;
}

/// ⚖️ A set that changes only the camera carries only the camera in its diff and its negative.
#[semio_framework_async_macros::async_test]
async fn setting_one_field_carries_only_that_field() {
    let mutation = DrawingPresenceMutation::Set { engagement_input: peer().engagement_input, camera: store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 } };
    let outcome = mutation.diff(&peer());
    assert!(outcome.diff().engagement_input.is_none() && outcome.diff().camera.is_some());
    assert_mutation_inverse_sum_law(&mutation, &peer()).await;
}


/// ⚖️ Sharing a gesture carries only the gesture fields, and clearing it restores them.
#[semio_framework_async_macros::async_test]
async fn sharing_a_gesture_leaves_the_rest_of_the_presence() {
    let mutation = DrawingPresenceMutation::Gesture { outline: Vec::new(), breaks: Vec::new(), transform: vec![1.0, 0.0, 0.0, 1.0, 5.0, 6.0] };
    let outcome = mutation.diff(&peer());
    assert!(outcome.diff().engagement_input.is_none() && outcome.diff().camera.is_none());
    assert_mutation_inverse_sum_law(&mutation, &peer()).await;
}
