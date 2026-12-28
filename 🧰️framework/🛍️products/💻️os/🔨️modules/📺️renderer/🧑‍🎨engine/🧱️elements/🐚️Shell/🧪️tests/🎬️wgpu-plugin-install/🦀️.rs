use super::*;

fn activation_fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🎬️artifact-activation/🔣️.json")).expect("neutral artifact activation corpus")
}

fn activation_rows(corpus: &Value) -> Vec<(&str, &str)> {
    corpus["rows"].as_array().unwrap().iter().map(|row| (row[0].as_str().unwrap(), row[1].as_str().unwrap())).collect()
}

/// 🧪️ Every kind the generated catalog claims resolves to exactly one plugin, and the two spellings a
/// descriptor declares (its own `ArtifactKindSpec.id` and the artifact kind its app surfaces name)
/// both land on the same owner. This is the table `switch_to_app`'s lazy install reads BEFORE a single
/// wasm module exists, so a silently empty one would make the hub unable to open anything it has not
/// already loaded — exactly the `Err("program missing")` this packet removed.
#[test]
fn every_declared_artifact_kind_names_one_owner() {
    let corpus = activation_fixture();
    let table = activation_rows(&corpus);
    assert!(table.len() > 1, "the generated catalog must claim more than one artifact kind");
    let mut kinds: Vec<&str> = table.iter().map(|(kind, _)| *kind).collect();
    kinds.sort_unstable();
    let before = kinds.len();
    kinds.dedup();
    assert_eq!(kinds.len(), before, "an artifact kind may be claimed by exactly one plugin");
    for (kind, plugin_id) in &table {
        assert_eq!(semio_renderer_wgpu_program_bridge::resolve_artifact_kind_activation_owner(kind, &table), Some(*plugin_id));
    }
    assert_eq!(semio_renderer_wgpu_program_bridge::resolve_artifact_kind_activation_owner("no.such.kind", &table), None);
    assert_eq!(semio_renderer_wgpu_program_bridge::resolve_artifact_kind_activation_owner("", &table), None);
    assert_eq!(semio_renderer_wgpu_program_bridge::resolve_artifact_kind_activation_owner("test.beta", &[]), None);
}

/// 🧪️ The host plugin and one unrelated plugin both claim their own kinds, so a hub session can name
/// an owner that is NOT itself — the whole point of the lazy install.
#[test]
fn the_host_plugin_is_not_the_owner_of_every_kind() {
    let corpus = activation_fixture();
    let rows = activation_rows(&corpus);
    let owners: std::collections::BTreeSet<&str> = rows.iter().map(|(_, plugin_id)| *plugin_id).collect();
    assert!(owners.len() > 1, "more than one plugin must own artifact kinds");
    assert_eq!(semio_renderer_wgpu_program_bridge::resolve_artifact_kind_activation_owner("test.beta", &rows), Some("foreign"));
    assert_eq!(semio_renderer_wgpu_program_bridge::resolve_artifact_kind_activation_owner("typed.beta", &rows), Some("foreign"));
}

/// 🧪️ `install_plugin` is a no-op for a resident plugin and refuses — rather than panicking or
/// silently succeeding — when this shell holds no program to read the modules root off. An empty
/// `plugins` list is the boot-fault case, not a reason to claim an install happened.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn installing_without_a_resident_program_is_refused() {
    let mut shell = ShellState::new(Vec::new(), "s".into(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    assert!(shell.plugins.plugin_install.is_none());
    let outcome = semio_framework_async::block_on(shell.plugins.install_plugin("foreign"));
    assert_eq!(outcome, Err("plugin modules root is unavailable".to_string()));
    assert!(shell.plugins.plugin_install.is_none(), "a refusal before any step boundary retains no install record");
}

/// 🧪️ Cancelling with nothing in flight is inert, and cancelling a settled record clears it — the
/// same "only the install's own next step may report `Cancelled`" posture `cancel_inference_proposal`
/// keeps for the retained inference port.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn cancelling_clears_only_a_settled_install_record() {
    let mut shell = ShellState::new(Vec::new(), "s".into(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    shell.plugins.cancel_plugin_install();
    assert!(shell.plugins.plugin_install.is_none());
    shell.plugins.plugin_install = Some(ShellPluginInstall::new("foreign".into(), ShellPluginInstallPhase::Failed("boom".into()), None, CancelToken::root_now()));
    shell.plugins.cancel_plugin_install();
    assert!(shell.plugins.plugin_install.is_none());
    let cancel = CancelToken::root_now();
    shell.plugins.plugin_install = Some(ShellPluginInstall::new("foreign".into(), ShellPluginInstallPhase::Loading, None, cancel.clone()));
    shell.plugins.cancel_plugin_install();
    assert!(shell.plugins.plugin_install.is_some(), "an in-flight install stays retained until its own next step boundary settles it");
    assert!(cancel.is_cancelled_now());
}

/// 🧪️ The modules root is read back off a resident program's artifact path, two levels up — the same
/// `<modules_root>/<plugin_id>/<file>.wasm` layout `load_wasm_plugins` publishes. Without a resident
/// program there is nothing to read, which is what the refusal above reports.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_modules_root_comes_from_a_resident_program() {
    assert_eq!(plugin_modules_root_of(&[]), None);
}

/// 🧪️ The opening relay's parser is target-neutral (O3): it is the first thing
/// `handle_open_artifact_relay` runs on BOTH targets now, so an app-only relay — the shape a browser
/// wgpu playground sends when it asks for a foreign kind it has not loaded — must parse into a
/// dialect with no document coordinate and the declared default role.
#[test]
fn an_app_only_relay_parses_into_a_dialect_with_no_document() {
    let args = serde_json::json!({ "artifactRef": "test.beta@1/*" });
    let target = open_artifact_relay_target("os.open-artifact", Some(&args)).expect("app-only relay");
    assert_eq!(target.artifact_ref, "test.beta@1/*");
    assert_eq!(target.dialect.artifact_kind, "test.beta");
    assert_eq!(target.role, semio_framework::AppRole::Editor);
    assert!(target.plugin_id.is_none() && target.app_id.is_none());
    assert!(target.document_id.is_none() && target.schema.is_none());
}

/// 🧪️ The exact hand-off the browser relay performs: the parsed dialect's kind is the key the
/// generated activation table answers with a plugin that is NOT resident in a single-plugin
/// playground, which is what makes `install_plugin` + `switch_to_app` a real foreign-kind open
/// rather than a no-op. Both halves of this pair compile for `wasm32-unknown-unknown`.
#[test]
fn a_parsed_relay_kind_resolves_to_its_declared_owner() {
    let corpus = activation_fixture();
    let rows = activation_rows(&corpus);
    let args = &corpus["relay"];
    let target = open_artifact_relay_target("os.open-artifact", Some(&args)).expect("relay");
    assert_eq!(semio_renderer_wgpu_program_bridge::resolve_artifact_kind_activation_owner(&target.dialect.artifact_kind, &rows), corpus["relay"]["expectedOwner"].as_str());
    let owners: std::collections::BTreeSet<&str> = rows.iter().map(|(_, plugin_id)| *plugin_id).collect();
    assert!(owners.len() > 1, "the relay must be able to name an owner other than whichever plugin hosts the shell");
}

/// 🧪️ Both coordinate pairs are all-or-nothing: a half app ref and a half document ref are refused
/// with their own codes rather than silently opening the wrong thing.
#[test]
fn half_a_coordinate_pair_is_refused() {
    let partial_app = serde_json::json!({ "artifactRef": "test.beta@1/*", "pluginId": "foreign" });
    assert_eq!(open_artifact_relay_target("os.open-artifact", Some(&partial_app)).unwrap_err(), "opening.partial-app-ref");
    let partial_document = serde_json::json!({ "artifactRef": "test.beta@1/*", "documentId": "index" });
    assert_eq!(open_artifact_relay_target("os.open-artifact", Some(&partial_document)).unwrap_err(), "opening.partial-document-ref");
    let no_ref = serde_json::json!({ "documentId": "index", "schema": "s.cad" });
    assert_eq!(open_artifact_relay_target("os.open-artifact", Some(&no_ref)).unwrap_err(), "opening.invalid-artifact-ref");
    assert_eq!(open_artifact_relay_target("os.open-artifact", None).unwrap_err(), "opening.invalid-args");
}

/// 🧪️ `os.open-artifact-with` is the explicit-app spelling: it refuses a relay that names no app,
/// where the plain `os.open-artifact` falls back to the kind's declared activation owner.
#[test]
fn the_explicit_spelling_requires_an_app_ref() {
    let args = serde_json::json!({ "artifactRef": "test.beta@1/*" });
    assert_eq!(open_artifact_relay_target("os.open-artifact-with", Some(&args)).unwrap_err(), "opening.explicit-app-required");
    let with_app = serde_json::json!({ "artifactRef": "test.beta@1/*", "pluginId": "foreign", "appId": "test.beta@1/*#editor" });
    let target = open_artifact_relay_target("os.open-artifact-with", Some(&with_app)).expect("explicit relay");
    assert_eq!(target.plugin_id.as_deref(), Some("foreign"));
    assert_eq!(target.app_id.as_deref(), Some("test.beta@1/*#editor"));
    assert_eq!(target.role, semio_framework::AppRole::Editor);
}

/// 🧪️ A surface-suffixed artifact ref carries its own role; disagreeing with an explicit `role`
/// argument — or with the app ref's own surface — is a refusal, never a silent pick of one of them.
#[test]
fn a_surface_ref_must_agree_with_every_other_role_spelling() {
    let mismatch = serde_json::json!({ "artifactRef": "test.beta@1/*#viewer", "role": "editor" });
    assert_eq!(open_artifact_relay_target("os.open-artifact", Some(&mismatch)).unwrap_err(), "opening.role-mismatch");
    let app_mismatch = serde_json::json!({ "artifactRef": "test.beta@1/*#viewer", "pluginId": "foreign", "appId": "test.beta@1/*#editor" });
    assert_eq!(open_artifact_relay_target("os.open-artifact", Some(&app_mismatch)).unwrap_err(), "opening.app-mismatch");
    let agreeing = serde_json::json!({ "artifactRef": "test.beta@1/*#viewer" });
    let target = open_artifact_relay_target("os.open-artifact", Some(&agreeing)).expect("surface relay");
    assert_eq!(target.role, semio_framework::AppRole::Viewer);
    assert_eq!(target.artifact_ref, "test.beta@1/*", "the surface suffix is normalized off the stored coordinate");
}

/// 🪪️ A native entry clone retains its generation; a recreated entry never aliases it.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn native_reload_detects_recreated_identical_entry() {
    let manifest = semio_framework::PluginManifest {
        plugin_id: "identity".into(), label: semio_ui_locale::LocalizedLabel::data("Identity"), version: "1".into(),
        apps: vec![], examples: vec![], capabilities: vec![], topic_contributions: vec![], commands: vec![], artifact_kinds: vec![], hosted_artifact_kinds: vec![], action_sets: vec![], dependencies: vec![], contributions: vec![], tags: vec![], child_slots: vec![],
    };
    let make = || semio_renderer_wgpu_program_bridge::ProgramBridgeEntry::from_wasm("identity".into(), None, None, std::path::PathBuf::from("identity.wasm"), manifest.clone()).unwrap();
    let first = make();
    assert!(first.same_native_identity(&first.clone()));
    assert!(!first.same_native_identity(&make()));
}

/// 🎯️ An input event from a previously presented band cannot cancel a different operation.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn retained_cancellation_targets_only_the_painted_plugin_operation() {
    let mut shell = ShellState::new(Vec::new(), "s".into(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let first = ShellPluginInstall::new("one".into(), ShellPluginInstallPhase::Loading, None, CancelToken::root_now());
    let old_id = first.operation_id();
    shell.plugins.plugin_install = Some(first);
    let cancel = CancelToken::root_now();
    let next = ShellPluginInstall::new("two".into(), ShellPluginInstallPhase::Resolving, None, cancel.clone());
    let next_id = next.operation_id();
    shell.plugins.plugin_install = Some(next);
    let dispatch = |shell: &mut ShellState, operation: u64| {
        semio_framework_async::block_on(ActionsCtx::of(shell).dispatch_action(ActionDescriptor {
            controller_id: "framework".into(),
            action: semio_renderer_wgpu_shell_plugins::CANCEL_PLUGIN_INSTALL_ACTION.into(),
            args: Some(semio_framework::DslValue::Object(vec![("operation".into(), semio_framework::DslValue::String(operation.to_string()))])),
        })).unwrap();
    };
    dispatch(&mut shell, old_id);
    assert!(!cancel.is_cancelled_now());
    dispatch(&mut shell, next_id);
    assert!(cancel.is_cancelled_now());
}

/// 🧪️ Drives real Hub group actions in one native Shell with release-produced artifacts.
#[cfg(not(target_arch = "wasm32"))]
#[test]
#[ignore = "requires a live authenticated Hub and release-produced native module catalogue"]
fn live_native_hub_group_actions_preserve_the_retained_session() {
    use std::time::{Duration, Instant};
    let modules = std::path::PathBuf::from(std::env::var("SEMIO_NATIVE_GROUP_MODULES").expect("release module root"));
    let anchor = std::env::var("SEMIO_NATIVE_GROUP_ANCHOR").expect("resident anchor plugin");
    let space = std::env::var("SEMIO_NATIVE_GROUP_SPACE").expect("authenticated Hub space");
    let tag = std::env::var("SEMIO_NATIVE_GROUP_TAG").expect("remote group tag");
    let entries = semio_framework_async::block_on(semio_renderer_wgpu_program_bridge::load_wasm_plugins(&anchor, &modules)).expect("release native modules");
    let mut shell = ShellState::new(entries, anchor, semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    semio_framework_async::block_on(ActionsCtx::of(&mut shell).boot()).expect("native Shell boot");
    let deadline = Instant::now() + Duration::from_secs(30);
    while shell.directory.identity.is_none() && Instant::now() < deadline {
        semio_framework_async::block_on(PointerCtx::of(&mut shell).pump_sync_events());
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(shell.directory.identity.is_some(), "live Hub identity unavailable");
    let session = shell.docs.session.as_ref().map(|s| (s.plugin_id.clone(), s.app.id.clone(), s.instance_id)).expect("anchor session retained");
    shell.directory.set_hub_workspace_open_space(Some(space));
    let dispatch = |shell: &mut ShellState, action: &str, args: Option<semio_framework::DslValue>| {
        semio_framework_async::block_on(ActionsCtx::of(shell).dispatch_action(ActionDescriptor { controller_id: "framework".into(), action: action.into(), args })).expect("framework action");
    };
    dispatch(&mut shell, "refreshHubPlugins", None);
    let deadline = Instant::now() + Duration::from_secs(30);
    while shell.directory.native_hub_plugin_roster().is_none() && Instant::now() < deadline {
        semio_framework_async::block_on(ActionsCtx::of(&mut shell).poll_native_plugin_reload());
        std::thread::sleep(Duration::from_millis(20));
    }
    let (offer, roster) = shell.directory.native_hub_plugin_roster().expect("authenticated native roster");
    let members: Vec<String> = roster.roster.packages.iter().filter(|p| p.tags.contains(&tag)).map(|p| p.plugin_id.clone()).collect();
    assert!(!members.is_empty(), "Hub roster has no selected tag");
    assert!(members.iter().all(|id| shell.plugins.plugins.iter().all(|entry| &entry.plugin_id != id)), "fixture group must not already reside");
    let args = || semio_renderer_wgpu_host_base::action_args_json!({ "tag": tag, "nativeHubOffer": offer.to_string() });
    let wait = |shell: &mut ShellState| {
        let deadline = Instant::now() + Duration::from_secs(120);
        while shell.plugins.native_hub_group_load.is_some() && Instant::now() < deadline {
            semio_framework_async::block_on(ActionsCtx::of(shell).poll_native_plugin_reload());
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(shell.plugins.native_hub_group_load.is_none(), "native Hub group timed out");
        assert_eq!(shell.docs.session.as_ref().map(|s| (s.plugin_id.clone(), s.app.id.clone(), s.instance_id)), Some(session.clone()), "anchor session changed");
    };
    dispatch(&mut shell, "loadPluginGroup", args()); wait(&mut shell);
    assert!(members.iter().all(|id| shell.plugins.plugins.iter().any(|entry| &entry.plugin_id == id)), "group load incomplete");
    let old: Vec<_> = shell.plugins.plugins.iter().filter(|entry| members.contains(&entry.plugin_id)).cloned().collect();
    dispatch(&mut shell, "reloadPluginGroup", args()); wait(&mut shell);
    assert!(old.iter().all(|entry| shell.plugins.plugins.iter().any(|current| current.plugin_id == entry.plugin_id && !current.same_native_identity(entry))), "reload did not replace every member");
    let before_cancel: Vec<_> = shell.plugins.plugins.iter().filter(|entry| members.contains(&entry.plugin_id)).cloned().collect();
    dispatch(&mut shell, "reloadPluginGroup", args());
    let operation = shell.plugins.plugin_install.as_ref().expect("reload operation").operation_id().to_string();
    dispatch(&mut shell, semio_renderer_wgpu_shell_plugins::CANCEL_PLUGIN_INSTALL_ACTION, semio_renderer_wgpu_host_base::action_args_json!({ "operation": operation }));
    wait(&mut shell);
    assert!(before_cancel.iter().all(|entry| shell.plugins.plugins.iter().any(|current| current.plugin_id == entry.plugin_id && current.same_native_identity(entry))), "cancel changed resident tenure");
    dispatch(&mut shell, "unloadPluginGroup", args()); wait(&mut shell);
    assert!(members.iter().all(|id| shell.plugins.plugins.iter().all(|entry| &entry.plugin_id != id)), "group unload incomplete");
}
