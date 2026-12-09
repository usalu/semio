//! 🎯️ The target inference of the native producer against the authored vectors of the portable contract and the cache policy.
//! @see ../targets.rs

use semio_framework_repo_graph_producer::assembly::{neutral_target, project_document};
use semio_framework_repo_graph_producer::targets::{bare_name, normalize, script_basename, Owner};
use serde_json::{json, Value};

fn owner(owns_script: bool, native: bool) -> Owner<'static> { Owner { name: "@x/a", root: "libs/a", workspace: "/w", owns_script, native, stage: None } }

#[test]
fn the_neutral_targets_equal_the_authored_contract_vectors() {
    let cases: Value = serde_json::from_str(include_str!("assembly-targets.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let actual = neutral_target(&case["target"]);
        match case.get("expected") {
            Some(expected) => assert_eq!(actual.as_ref().unwrap(), expected, "{}", case["id"]),
            None => assert!(actual.is_err(), "{}", case["id"]),
        }
    }
}

#[test]
fn the_script_basename_and_the_emoji_stripped_names_follow_the_policy() {
    assert_eq!(script_basename(), "📜️script.ts");
    assert_eq!(bare_name("🏭️generator-build"), "generator-build");
}

#[test]
fn the_owner_script_runs_from_its_own_root_and_the_shorthand_moves_into_the_options() {
    let owned = normalize("lint", &json!({"command": "repo x"}), &owner(true, false)).unwrap();
    assert_eq!(owned["options"], json!({"cwd": "libs/a", "command": "repo x"}));
    let shared = normalize("lint", &json!({"command": "repo x"}), &owner(false, false)).unwrap();
    assert_eq!(shared["options"], json!({"command": "repo x"}));
    assert!(normalize("lint", &json!({"command": "repo x", "options": {"command": "repo y"}}), &owner(false, false)).is_err());
}

#[test]
fn the_cache_policy_classes_continuous_uncached_and_unclassified_targets() {
    let serve = normalize("serve", &json!({}), &owner(false, false)).unwrap();
    assert_eq!((&serve["cache"], &serve["continuous"], &serve["metadata"]["semio"]["cache"]["class"]), (&json!(false), &json!(true), &json!("continuous")));
    let publish = normalize("publish-docs", &json!({"command": "repo p"}), &owner(false, false)).unwrap();
    assert_eq!(publish["metadata"]["semio"]["cache"], json!({"version": 1, "class": "side-effecting", "reason": "publishes-remote"}));
    let strange = normalize("zzz", &json!({"command": "repo z"}), &owner(false, false)).unwrap();
    assert_eq!((&strange["cache"], &strange["metadata"]["semio"]["cache"]["class"]), (&json!(false), &json!("unclassified")));
    let refused = json!({"metadata": {"semio": {"cache": {"version": 1, "class": "deterministic", "reason": "nonsense"}}}});
    assert!(normalize("check", &refused, &owner(false, false)).is_err());
}

#[test]
fn the_native_targets_hash_the_native_groups_and_keep_their_replay_claim() {
    let target = json!({"executor": "repo:script", "cache": true, "outputs": [], "inputs": ["nativeTestSources", "^nativeTestSources"], "options": {"command": "repo x native cargo test"}, "metadata": {"semio": {"execution": {"version": 1, "kind": "native", "scope": "test"}}}});
    let normalized = normalize("test", &target, &owner(false, true)).unwrap();
    assert_eq!(normalized["cache"], json!(true));
    assert_eq!(normalized["inputs"], json!(["nativeTestSources", "^nativeTestSources", {"env": "SEMIO_BUILD_MODE"}]));
}

#[test]
fn the_build_modes_fix_the_configuration_of_the_named_targets() {
    let release = normalize("build-release", &json!({"command": "repo b"}), &owner(false, false)).unwrap();
    assert_eq!(release["defaultConfiguration"], json!("release"));
    assert_eq!(release["configurations"]["prototype"]["env"], json!({"SEMIO_BUILD_MODE": "prototype"}));
    assert_eq!(release["metadata"]["semio"]["buildMode"]["fixed"], json!("release"));
    let plain = normalize("lint", &json!({}), &owner(false, false)).unwrap();
    assert_eq!(plain["defaultConfiguration"], json!("prototype"));
}

#[test]
fn the_project_document_keys_the_targets_by_their_plain_names() {
    let node = json!({"targets": {"serve": {}}, "namedInputs": {}});
    let project = project_document(&owner(false, false), &node, &node["targets"], None, &[]).unwrap();
    assert_eq!(project["targets"]["serve"]["execution"], json!({"kind": "command"}));
}
