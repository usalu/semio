//! 🧪️ Root choice follows the independent language-neutral corpus.
use super::*;
use semio_framework_value::{effect_fixture, RetainedCloneGrant};

#[test]
fn paid_root_selection_matches_neutral_corpus_with_bounded_tie_comparisons() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 8 };
    for case in fixture["cases"].as_array().unwrap() {
        let paths = case["paths"].as_array().unwrap(); let mut policy = PackageRootPolicy::default(); let mut compared = 0;
        for (ordinal, path) in paths.iter().enumerate() {
            let path = path.as_str().unwrap().as_bytes();
            assert!(effect_fixture::with_effect(RetainedCloneGrant::default(), 64, &mut None, |effect| policy.begin(ordinal, effect)).unwrap().is_none());
            assert!(effect_fixture::with_effect(grant, 64, &mut None, |effect| policy.begin(ordinal, effect)).unwrap().is_some());
            for &byte in path {
                assert!(effect_fixture::with_effect(RetainedCloneGrant::default(), 64, &mut None, |effect| policy.push(byte, effect)).unwrap().is_none());
                assert!(effect_fixture::with_effect(grant, 64, &mut None, |effect| policy.push(byte, effect)).unwrap().is_some());
            }
            let (_, decision) = effect_fixture::with_effect(grant, 64, &mut None, |effect| policy.end(effect)).unwrap().unwrap();
            if decision == RootCandidateDecision::Compare {
                let best = paths[policy.best().unwrap()].as_str().unwrap().as_bytes();
                for at in 0..=path.len().max(best.len()) {
                    compared += 1;
                    let (_, done) = effect_fixture::with_effect(grant, 64, &mut None, |effect| policy.compare(path.get(at).copied(), best.get(at).copied(), effect)).unwrap().unwrap();
                    if done { break; }
                }
                assert_eq!(policy.phase(), RootPolicyPhase::Idle);
            }
        }
        let expected = case["winner"].as_u64().map(|value| value as usize);
        assert_eq!(policy.best(), expected, "{}", case["name"]);
        let total: usize = paths.iter().map(|path| path.as_str().unwrap().len()).sum();
        assert!(compared <= total + paths.len());
        assert!(effect_fixture::with_effect(grant, 64, &mut None, |effect| policy.close(effect)).unwrap().is_some());
        assert_eq!(policy.phase(), RootPolicyPhase::Closed);
    }
}

#[test]
fn policy_rejects_out_of_order_candidates_and_inconsistent_compare_lengths() {
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 8 };
    let mut policy = PackageRootPolicy::default();
    assert!(effect_fixture::with_effect(grant, 64, &mut None, |effect| policy.begin(1, effect)).is_err());
    for (ordinal, name) in ["b.gltf", "a.gltf"].into_iter().enumerate() {
        effect_fixture::with_effect(grant, 64, &mut None, |effect| policy.begin(ordinal, effect)).unwrap().unwrap();
        for byte in name.bytes() { effect_fixture::with_effect(grant, 64, &mut None, |effect| policy.push(byte, effect)).unwrap().unwrap(); }
        let (_, decision) = effect_fixture::with_effect(grant, 64, &mut None, |effect| policy.end(effect)).unwrap().unwrap();
        if decision == RootCandidateDecision::Compare { assert!(effect_fixture::with_effect(grant, 64, &mut None, |effect| policy.compare(None, Some(b'b'), effect)).is_err()); }
    }
    effect_fixture::with_effect(grant, 64, &mut None, |effect| policy.close(effect)).unwrap().unwrap();
}
