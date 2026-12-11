#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct ActorId(u64);
#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏊️kernel-pool/📥️lifted/🗃️kernel-retained-state/original-replay-outcomes.rs"]
mod production;
#[test]
fn original_owner_moves_once_and_rejects_replacement() {
    use production::*;
    let mut store = OriginalReplayOutcomes::new(2);
    let a = OriginalReplayOutcomeOwner { instance: 4, actor: ActorId(16385), job: 9 };
    let stale = OriginalReplayOutcomeOwner { actor: ActorId(16386), ..a };
    let b = OriginalReplayOutcomeOwner { instance: 5, actor: ActorId(32769), job: 10 };
    assert!(store.reserve(a));
    assert!(!store.reserve(stale));
    assert!(store.reserve(b));
    store.publish(a, ("export-ready", "terminal-page"));
    assert!(store.take(stale).is_none());
    assert_eq!(store.take(a), Some(("export-ready", "terminal-page")));
    assert!(store.take(a).is_none());
    store.release(b);
    assert!(store.reserve(stale));
}
