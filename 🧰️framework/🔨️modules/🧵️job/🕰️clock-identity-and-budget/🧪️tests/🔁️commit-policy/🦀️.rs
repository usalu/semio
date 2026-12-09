//! 🔁️ A history move or a host-only shell-history verb issued while the root advanced is accepted against the live root, never refused as stale; every other commit stays strict.

use crate::{validate_commit_with, CommitPolicy, CommitValidation, Generation, Operation, OperationId, RevisionId};

/// 🧫️ The language-neutral law: the moved-on document and the verbs of each policy.
fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔁️commit-policy-law.json")).expect("commit-policy law fixture")
}

fn moved_on() -> (Operation, RevisionId, Generation) {
    let moved = &law()["movedOn"];
    let number = |key: &str| moved[key].as_u64().expect("moved-on number");
    (Operation::new(OperationId(1), RevisionId(number("baseRevision")), Generation(number("generation")), 0), RevisionId(number("liveRevision")), Generation(number("liveGeneration")))
}

fn verbs(policy: &str) -> Vec<String> {
    law()[policy].as_array().expect("verb list").iter().map(|verb| verb.as_str().expect("verb").to_string()).collect()
}

#[test]
fn a_rebasing_commit_issued_while_the_root_advanced_is_accepted_not_stale() {
    let (op, revision, generation) = moved_on();
    assert!(matches!(validate_commit_with(CommitPolicy::Strict, &op, revision, generation), CommitValidation::Stale { .. }));
    assert_eq!(validate_commit_with(CommitPolicy::RebaseOnLive, &op, revision, generation), CommitValidation::Accepted);
    assert_eq!(validate_commit_with(CommitPolicy::RebaseOnLive, &op, op.base_revision, op.generation), CommitValidation::Accepted);
}

#[test]
fn only_the_history_moves_and_the_host_only_verbs_rebase_and_every_other_verb_stays_strict() {
    let (op, revision, generation) = moved_on();
    for (policy, rebases) in [("rebaseOnLive", true), ("strict", false)] {
        for verb in verbs(policy) {
            let accepted = validate_commit_with(CommitPolicy::for_verb(&verb), &op, revision, generation) == CommitValidation::Accepted;
            assert_eq!(accepted, rebases, "{verb}");
        }
    }
}
