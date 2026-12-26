//! 🪜️ The stages of a store replacement.

use semio_plugin_document_media::{ActiveArtifactStoreReplacementState, STORE_REPLACEMENT_STAGES};

/// 📊️ LAW: along the success path the replacement stage never decreases and ends at the announced stage count, so the archive load's `completed` stays monotonic and never exceeds its `total`.
#[test]
fn the_success_path_walks_monotonic_stages_ending_at_the_announced_count() {
    use ActiveArtifactStoreReplacementState::*;
    let path = [Initializing, AwaitingMembers, OpeningMembers, ValidatingClosure, PreparingCandidateViews, CandidateReady, RetiringCommittedMembers, RetiringCommittedStore, Complete];
    let stages = path.map(ActiveArtifactStoreReplacementState::stage);
    assert!(stages.windows(2).all(|pair| pair[0] <= pair[1]), "{stages:?}");
    assert_eq!(stages.last().copied(), Some(STORE_REPLACEMENT_STAGES));
    assert!(stages.iter().all(|stage| *stage <= STORE_REPLACEMENT_STAGES));
}
