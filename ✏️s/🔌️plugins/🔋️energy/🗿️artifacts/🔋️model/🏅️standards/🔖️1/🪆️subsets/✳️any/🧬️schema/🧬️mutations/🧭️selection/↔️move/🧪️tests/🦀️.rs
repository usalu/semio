//! 🧪️ `move-selection` laws over the committed quintets, written and cross-checked by the ticket's independent Python oracle.

use crate::fixtures::{self, Case};

fn case(directory: &'static str) -> Case {
    Case::load("move-selection", directory, || unreachable!("these quintets are written by the Python oracle"))
}

#[semio_framework_async_macros::async_test]
async fn committed_moves_apply_and_restore_exactly() {
    for directory in ["🧭️selection/↔️move/✅️translates", "🧭️selection/↔️move/✅️dissolves", "🧭️selection/↔️move/✅️pushes", "🧭️selection/↔️move/✅️slides"] {
        let case = case(directory);
        fixtures::assert_forward(&case);
        fixtures::assert_inverse(&case);
        fixtures::assert_canonical(&case);
        fixtures::assert_outcome(&case);
        fixtures::assert_diff(&case);
        fixtures::assert_diff_canonical(&case);
        fixtures::assert_diff_applies(&case);
        fixtures::assert_semantics(&case).await;
        fixtures::assert_laws(&case).await;
        fixtures::assert_inverse_sum(&case);
    }
}

#[semio_framework_async_macros::async_test]
async fn refused_moves_change_nothing() {
    for directory in ["🧭️selection/↔️move/⛔️overlaps", "🧭️selection/↔️move/⛔️missing"] {
        let case = case(directory);
        fixtures::assert_forward(&case);
        fixtures::assert_canonical(&case);
        fixtures::assert_outcome(&case);
        fixtures::assert_diff(&case);
    }
}

#[semio_framework_async_macros::async_test]
async fn every_moved_id_is_an_operation_target() {
    use semio_s_artifact_energy_model_native_mutations::target::ArtifactOperationTargets;
    let moved: crate::selection_mutations::MoveSelection = crate::selection_mutations::MoveSelection { ids: vec![crate::model::EntityId(0), crate::model::EntityId(1205)], offset_m: [1.0, 0.0, 0.0] };
    let mut written = [0u8; 10];
    assert_eq!((moved.len(), moved.segment_len(1).unwrap()), (2, 4));
    assert_eq!(moved.read_segment(1, 1, &mut written).unwrap(), 3);
    assert_eq!(&written[..3], b"205");
    assert!(moved.segment_len(2).is_err());
}
