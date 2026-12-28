//! 📦️ Drives tag transitions in one retained native shell against a published and authorized Hub space.

use semio_renderer_wgpu_program_bridge::ProgramBridgeEntry;
use semio_renderer_wgpu_shell_actions::ActionsCtx;
use semio_renderer_wgpu_shell_plugins::{CANCEL_PLUGIN_INSTALL_ACTION, ShellPluginInstallPhase};
use semio_renderer_wgpu_shell_pointer::PointerCtx;
use semio_renderer_wgpu_shell_state::ShellState;
use semio_ui_declaration::layout::ActionDescriptor;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

async fn pump_until(shell: &mut ShellState, label: &str, ready: impl Fn(&ShellState) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(60);
    while !ready(shell) {
        assert!(Instant::now() < deadline, "native shell did not settle {label}");
        PointerCtx::of(shell).pump_sync_events().await;
        std::thread::sleep(Duration::from_millis(20));
    }
}

async fn action(shell: &mut ShellState, name: &str, args: Option<semio_framework::DslValue>) {
    let request = ActionDescriptor { controller_id: "framework".into(), action: name.into(), args };
    ActionsCtx::of(shell).dispatch_action(request).await.unwrap_or_else(|error| panic!("{name}: {error}"));
}

fn retained_members(shell: &ShellState, ids: &[String]) -> BTreeMap<String, ProgramBridgeEntry> {
    shell.plugins.plugins.iter().filter(|entry| ids.contains(&entry.plugin_id))
        .map(|entry| (entry.plugin_id.clone(), entry.clone())).collect()
}

fn step(shell: &ShellState, action: &str, terminal: &str, generation: Option<u64>) -> Value {
    let session = shell.docs.session.as_ref().expect("group action must retain the mounted host session");
    let (offer, _) = shell.directory.native_hub_plugin_roster().expect("group action must retain the published offer");
    json!({
        "action": action,
        "terminal": terminal,
        "generation": generation.map(|generation| generation.to_string()),
        "session": format!("{}:{}:{}", session.plugin_id, session.app.id, session.instance_id),
        "host": std::process::id().to_string(),
        "offer": offer.to_string()
    })
}

#[test]
#[ignore = "requires a live trusted Hub with released packages and a native Space boot module"]
fn native_hub_group_hot_swap_retains_the_mounted_session() {
    semio_os_kernel::os_directory::identity::claim_inherited_local_hub_credential("native").expect("protected native Hub credential");
    let root = std::env::var_os("SEMIO_NATIVE_GROUP_MODULES_ROOT").expect("native module root");
    let space = std::env::var("SEMIO_NATIVE_GROUP_SPACE_ID").expect("authorized Hub space");
    let fixture: Value = serde_json::from_str(include_str!("🧪️native-hub-group.json")).expect("native group contract");
    let tag = fixture["tag"].as_str().expect("group tag");
    let _owner = super::RENDERER_IO_TEST_OWNER.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    crate::native_entrypoint::drive_native_entrypoint(async {
        let axes = (semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        let catalog = semio_os_kernel::native_catalog::configured_native_catalog_v1().expect("published native catalog");
        crate::install_plugin_catalog_v1(catalog).expect("install native catalog");
        let variant = fixture["hostVariant"].as_str().expect("host runtime variant");
        let mut shell = semio_renderer_wgpu_native_probe::boot_native_smoke_shell(variant, std::path::Path::new(&root), Vec::new(), axes).await.expect("boot native Space");
        let session = shell.docs.session.as_ref().expect("mounted Space application");
        assert_eq!(json!(session.plugin_id), fixture["hostPlugin"]);
        pump_until(&mut shell, "verified Hub authority", |shell| shell.directory.verified_session_authority.is_some()).await;
        shell.directory.set_hub_workspace_open_space(Some(space.clone()));
        action(&mut shell, "refreshHubPlugins", None).await;
        pump_until(&mut shell, "Hub roster", |shell| shell.directory.native_hub_plugin_roster().is_some()).await;
        let (offer, roster) = shell.directory.native_hub_plugin_roster().expect("active Hub offer");
        let ids: Vec<_> = roster.roster.packages.iter().filter(|package| package.tags.iter().any(|entry| entry == tag)).map(|package| package.plugin_id.clone()).collect();
        assert_eq!(json!(ids), fixture["members"]);
        assert!(retained_members(&shell, &ids).is_empty(), "group must be dormant at boot");
        let initial = step(&shell, "initial", "succeeded", None);
        let mut observations = Vec::new();
        let mut previous = BTreeMap::new();
        let mut generation = None;
        for row in fixture["actions"].as_array().expect("group actions") {
            let name = row["action"].as_str().expect("action name");
            let verb = row["verb"].as_str().expect("framework verb");
            let expected = row["terminal"].as_str().expect("terminal outcome");
            let args = semio_renderer_wgpu_host_base::action_args_json!({ "tag": tag, "nativeHubOffer": offer.to_string() });
            action(&mut shell, verb, args).await;
            let install = shell.plugins.plugin_install.as_ref().expect("group operation started");
            let operation = install.operation_id();
            assert!(install.is_running());
            if expected == "cancelled" {
                let args = semio_renderer_wgpu_host_base::action_args_json!({ "operation": operation.to_string() });
                action(&mut shell, CANCEL_PLUGIN_INSTALL_ACTION, args).await;
            }
            pump_until(&mut shell, name, |shell| shell.plugins.native_hub_group_load.is_none()).await;
            let terminal = match shell.plugins.plugin_install.as_ref().map(|install| &install.phase) {
                None => "succeeded",
                Some(ShellPluginInstallPhase::Cancelled) => "cancelled",
                Some(phase) => panic!("{name} settled as {phase:?}"),
            };
            assert_eq!(terminal, expected, "{name}");
            let members = retained_members(&shell, &ids);
            if row["mounted"].as_bool().expect("mounted expectation") {
                assert_eq!(members.len(), ids.len(), "{name}");
                for (id, entry) in &members {
                    let retained = previous.get(id).is_some_and(|prior| entry.same_native_identity(prior));
                    assert_eq!(retained, expected == "cancelled", "{name}: {id}");
                }
                if expected == "succeeded" { generation = Some(operation); }
            } else {
                assert!(members.is_empty(), "{name}");
                generation = None;
            }
            let observation = step(&shell, name, terminal, generation);
            for field in ["host", "session", "offer"] {
                assert_eq!(observation[field], initial[field], "{name}: {field}");
            }
            observations.push(observation);
            previous = members;
        }
        let evidence = json!({ "tag": tag, "space": space, "host": initial["host"], "session": initial["session"], "offer": initial["offer"], "steps": observations });
        println!("native-hub-group-evidence {evidence}");
    });
}
