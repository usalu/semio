//! ✏️ `change-joint-col-moment-rd-nm` diff — patches the one field of the addressed row; a missing target is a `mutation.target-missing`.

use crate::change_joint_col_moment_rd_nm::ChangeJointColMomentRdNm;
use semio_s_artifact_norm_en1998_diff::{En1998Diff, En1998JointDelta, En1998JointPatch};
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

pub fn diff(payload: &ChangeJointColMomentRdNm, base: &En1998Snapshot) -> protocol::MutationOutcome<En1998Diff> {
    if !payload.new_column_moment_rd_nm.is_finite() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be finite.", Vec::<String>::new());
    }
    let Some(row) = base.joints.get(payload.index) else {
        return protocol::MutationOutcome::error("mutation.target-missing", "joint", Vec::<String>::new());
    };
    if row.column_moment_rd_nm == payload.new_column_moment_rd_nm {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The joint already has this value.");
    }
    let patch = En1998JointPatch { column_moment_rd_nm: Some(payload.new_column_moment_rd_nm), ..Default::default() };
    protocol::MutationOutcome::new(En1998Diff { joints: En1998JointDelta::modification(&row.id, patch), ..Default::default() })
}
