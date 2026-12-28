//! ✂️ A withdrawal of 8 192 operations leaves as operations that each fit.

use super::{history_transition_envelope, history_transition_from_envelope, HistoryTransition};
use semio_framework_replication_ids::{ActorId, ArtifactId, HybridLogicalTimestamp, MutationId};

#[test]
fn a_withdrawal_of_8192_operations_is_split_into_operations_that_fit() {
    let ids: Vec<MutationId> = (0..8_192).map(|at| MutationId(format!("{}#{at:04}", "e".repeat(64)))).collect();
    let parts = HistoryTransition::Revert { mutation_ids: ids.clone() }.parts();
    assert!(parts.len() > 1);
    let mut joined = Vec::new();
    for part in &parts {
        let envelope = history_transition_envelope(part, &ArtifactId("d".into()), &ActorId("a".into()), Vec::new(), HybridLogicalTimestamp::new(0, 1));
        assert!(envelope.diff.payload.len() <= 262_144);
        let Some(HistoryTransition::Revert { mutation_ids }) = history_transition_from_envelope(&envelope).expect("a transition") else { panic!("a withdrawal") };
        joined.extend(mutation_ids);
    }
    assert_eq!(joined, ids);
    assert_eq!(HistoryTransition::Revert { mutation_ids: ids[..3].to_vec() }.parts().len(), 1);
}
