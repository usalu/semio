//! 🧰️ Document render, plugin install and native loading: the document render JS door, the browser value retirement, the invocation packs, the plugin entry parsing, the JS plugin and extension install doors, the plugin host config and the native plugin loading. See [`super`].

use super::*;

#[cfg(target_arch = "wasm32")]
#[path = "🌐️browser.rs"]
mod browser;
#[cfg(target_arch = "wasm32")]
pub(super) use browser::{get_fn, invocation_pack_base64, render_browser_document, render_with_document_js, view_state_pack_base64};
#[cfg(target_arch = "wasm32")]
pub use browser::{PreparedJsPluginReload, BrowserHubPlugin, BrowserHubSnapshot, can_discover_js_hub_plugins, discover_js_hub_plugins, js_plugin_reload_progress, wake_js_plugin_reload, can_reload_js_plugin_group, cancel_js_plugin_install, cancel_js_plugin_reload, install_js_plugin, settle_js_plugin_install, prepare_js_plugin_group, prepare_js_plugin_reload, prepare_js_scoped_plugin_reload, retire_js_plugin, retire_js_plugin_group, js_extension_install_door_available, js_plugin_install_door_available, parse_plugin_entries, on_demand_status_notice, resolve_on_demand_owners, retire_js_extension, sync_js_extension_records, js_plugin_suppressed, read_js_extension_store_roster, read_js_extension_store_groups, browser_extension_store_configured, js_active_store_owners};


/// 🎟️ Names a refused resident reservation against the ledger it was refused by.
///
/// ⚖️ `UiResidentFault::Capacity` alone says nothing actionable: the aggregate is process-wide and
/// shared by every retained root the renderer, the reconciler and this bridge hold at once, so the
/// only diagnostic that can be acted on is WHAT was asked for beside WHAT was already committed. A
/// bare `Capacity` was reported six times in one refresh with no way to tell an oversized surface
/// from an un-retired previous set (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
pub fn retained_publication_refusal(body_key: &str, error: ui_contract::UiDocumentPublishError) -> String {
    let ui_contract::UiDocumentPublishError::Permit { fault, items, bytes } = error else {
        return format!("retained document for surface '{body_key}' was refused: {error:?}");
    };
    let ledger = ui_contract::UiResidentPermit::snapshot().ok();
    let census = ledger.map_or_else(
        || "ledger unreadable".to_string(),
        |snapshot| {
            format!(
                "committed items {}/{} bytes {}/{} roots {}/{} (fixed backing {})",
                snapshot.items,
                ui_contract::UI_RESIDENT_AGGREGATE_ITEMS,
                snapshot.bytes,
                ui_contract::UI_RESIDENT_AGGREGATE_BYTES,
                snapshot.used_slots,
                ui_contract::UI_RESIDENT_SLOTS,
                ui_contract::UiResidentPermit::contract_backing_bytes(),
            )
        },
    );
    format!("retained document permit failed: {fault:?} ({}) — surface '{body_key}' asked items {items} bytes {bytes}; {census}", fault.reason())
}

//#region 🏠️🧳️PluginHostConfig
/// 🎬️ Resolves an artifact activation from the caller's exact declared capability rows.
pub fn resolve_artifact_kind_activation_owner<'a>(artifact_kind: &str, declarations: &'a [(&str, &'a str)]) -> Option<&'a str> {
    declarations.iter().find_map(|(kind, owner)| (*kind == artifact_kind).then_some(*owner))
}
//#endregion 🏠️🧳️PluginHostConfig

pub fn filter_plugins(entries: Vec<ProgramBridgeEntry>, _plugin_filter: &str) -> Vec<ProgramBridgeEntry> {
    entries
}

#[cfg(not(target_arch = "wasm32"))]
/// 📋️ Loads only the completed components named by the build runtime manifest.
pub async fn load_wasm_plugins(plugin_filter: &str, modules_root: &std::path::Path) -> Result<Vec<ProgramBridgeEntry>, String> {
    use crate::native_runtime_modules::{NativeJsonPages, NativeRuntimeManifest};
    let bytes=semio_renderer_wgpu_kernel_protocol::read_renderer_source_bytes(&modules_root.join("🔣️runtime.json"),NATIVE_RUNTIME_MANIFEST_MAX_BYTES).await.map_err(|error|error.to_string())?;
    let runtime=NativeRuntimeManifest::read(NativeJsonPages::new(std::iter::once(bytes.bytes())),plugin_filter);
    drop(bytes);
    let mut entries = Vec::new();
    for module in runtime?.modules {
        let descriptor = read_descriptor_manifest(&modules_root.join(module.descriptor_path), &module.plugin_id).await?;
        let kinds = native_artifact_kinds(&descriptor.activation_events);
        entries.push(ProgramBridgeEntry::from_wasm(module.plugin_id, Some(descriptor.package_id), Some(module.wasm_sha256), modules_root.join(module.wasm_path), descriptor.manifest)?.with_native_consumes(module.consumes).with_native_artifact_kinds(kinds));
    }
    Ok(entries)
}

/// 🧩️ One program from a hub-resolved execution target: the verified component and semantic descriptor files the
/// shell's resolution stored (`ExecutionTargetModuleStore`), bound by the lease package's shipped `ComponentReceiptV1`.
/// The hub serves the descriptor as the canonical pack of its `PackageDescriptor`; it is admitted only when it decodes,
/// re-encodes to exactly its own bytes, is version 1, names this plugin, and the receipt binds exactly that package and
/// those descriptor bytes — the same admission the semio MCP remote workspace applies to the same bytes.
#[cfg(not(target_arch = "wasm32"))]
pub async fn load_resolved_program(plugin_id: &str, component: &std::path::Path, descriptor: &std::path::Path, receipt: &semio_os_kernel::os_component_receipt::ComponentReceiptV1) -> Result<ProgramBridgeEntry, String> {
    load_receipted_native_program(plugin_id, component, descriptor, receipt, semio_os_kernel::os_component_receipt::ComponentProfileV1::Release).await
}

/// 🪢️ Loads a producer-leased local model only after its canonical receipt binds the offered identity.
#[cfg(not(target_arch = "wasm32"))]
pub async fn load_leased_native_program(plugin_id: &str, package_id: &str, wasm_sha256: &str, descriptor_sha256: &str, root: &std::path::Path, selected_profile: &str, consumes: Vec<String>, lease: std::sync::Arc<semio_renderer_wgpu_host_base::native_generation_channel::NativeModelLease>) -> Result<ProgramBridgeEntry, String> {
    use semio_os_kernel::os_component_receipt::{ComponentReceiptV1, COMPONENT_RECEIPT_FILE, COMPONENT_RECEIPT_MAX_BYTES};
    let profile = match selected_profile { "prototype" => semio_os_kernel::os_component_receipt::ComponentProfileV1::Prototype, "release" => semio_os_kernel::os_component_receipt::ComponentProfileV1::Release, _ => return Err("native generation profile invalid".into()) };
    if !root.is_absolute() { return Err("native generation root is not absolute".into()); }
    if !lease.authorizes(plugin_id, package_id, wasm_sha256, descriptor_sha256, root, selected_profile, &consumes) { return Err("native generation lease does not name this model".into()); }
    let receipt_bytes = semio_renderer_wgpu_kernel_protocol::read_renderer_source_bytes(&root.join(COMPONENT_RECEIPT_FILE), COMPONENT_RECEIPT_MAX_BYTES as u64).await.map_err(|error| error.to_string())?;
    let receipt = ComponentReceiptV1::decode_canonical(receipt_bytes.bytes()).map_err(|error| error.to_string())?;
    if !lease.authorizes(plugin_id, package_id, wasm_sha256, descriptor_sha256, root, selected_profile, &consumes) { return Err("native generation authority is unavailable".into()); }
    if receipt.plugin_id != plugin_id || receipt.package_id != package_id || receipt.wasm_sha256 != wasm_sha256 || receipt.semantic_descriptor_sha256 != descriptor_sha256 || receipt.profile != profile {
        return Err("native generation offer does not match its receipt".into());
    }
    let mut entry = load_receipted_native_program(plugin_id, &root.join("📦️component.wasm"), &root.join("🛂️.descriptor.semio"), &receipt, profile).await?;
    if !lease.authorizes(plugin_id, package_id, wasm_sha256, descriptor_sha256, root, selected_profile, &consumes) { return Err("native generation authority is unavailable".into()); }
    entry = entry.with_native_consumes(consumes);
    entry.retain_native_generation(lease, receipt.wasm_bytes);
    Ok(entry)
}

#[cfg(not(target_arch = "wasm32"))]
async fn load_receipted_native_program(plugin_id: &str, component: &std::path::Path, descriptor: &std::path::Path, receipt: &semio_os_kernel::os_component_receipt::ComponentReceiptV1, profile: semio_os_kernel::os_component_receipt::ComponentProfileV1) -> Result<ProgramBridgeEntry, String> {

    use semio_framework_value::FromValue;
use semio_framework_value::ToValue;
    let bytes=semio_renderer_wgpu_kernel_protocol::read_renderer_source_bytes(descriptor,semio_os_kernel::os_directory::DOCUMENT_EXECUTION_TARGET_DESCRIPTOR_MAX_BYTES).await.map_err(|error|error.to_string())?;
    let wire=bytes.bytes();
    let value = store::pack_rt::decode_wire_value(wire).map_err(|_| "hub execution-target descriptor is not a canonical pack".to_string())?;
    let package = semio_framework::manifest::PackageDescriptor::from_value(value.clone()).map_err(|_| "hub execution-target descriptor is not a package descriptor".to_string())?;
    if store::pack_rt::encode_wire_value(&value).as_slice() != wire || store::pack_rt::encode_wire_value(&package.to_value()).as_slice() != wire {
        return Err("hub execution-target descriptor is not its exact canonical package projection".into());
    }
    if package.descriptor_version != 1 || package.manifest.plugin_id != plugin_id || receipt.binds(profile, plugin_id, &package.package_id, &receipt.wasm_sha256, &semio_framework_hash::sha256_hex(wire)).is_err() {
        return Err((format!("hub execution-target descriptor identity mismatch: {plugin_id}")).into());
    }
    let kinds = native_artifact_kinds(&package.activation_events);
    Ok(ProgramBridgeEntry::from_wasm(plugin_id.to_string(), Some(package.package_id), Some(receipt.wasm_sha256.clone()), component.to_path_buf(), package.manifest.resolved())?.with_native_artifact_kinds(kinds))
}

/// 🎬️ Keeps the descriptor's declared native artifact activation order.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn native_artifact_kinds(events: &[semio_framework::kernel::ActivationEvent]) -> Vec<String> {
    events.iter().filter_map(|event| match event {
        semio_framework::kernel::ActivationEvent::OnArtifactKind { kind } => Some(kind.clone()),
        _ => None,
    }).collect()
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "../../../🧪️tests/🔬️native-activation/🦀️.rs"]
mod native_activation_tests;

/// 📏️ The native runtime manifest's own bound (`NativeRuntimeManifest::read` refuses more).
#[cfg(not(target_arch = "wasm32"))]
const NATIVE_RUNTIME_MANIFEST_MAX_BYTES: u64 = 1024 * 1024;

/// 🧾️ Reads the matching completed semantic descriptor across borrowed native payload pages; the runtime manifest's own
/// `wasmSha256` is the component identity it is loaded under.
#[cfg(not(target_arch = "wasm32"))]
async fn read_descriptor_manifest(path: &std::path::Path, plugin_id: &str) -> Result<semio_framework::manifest::PackageDescriptor, String> {

    let bytes=semio_renderer_wgpu_kernel_protocol::read_renderer_source_bytes(path,semio_os_kernel::os_directory::DOCUMENT_EXECUTION_TARGET_DESCRIPTOR_MAX_BYTES).await.map_err(|error|error.to_string())?;
    let descriptor=serde_json::from_slice::<semio_framework::manifest::PackageDescriptor>(bytes.bytes());
    drop(bytes);
    let descriptor = descriptor.map_err(|error| format!("Native descriptor {}: {error}", path.display()))?;
    if descriptor.manifest.plugin_id != plugin_id {
        return Err((format!("Native descriptor identity mismatch: {plugin_id}")).into());
    }
    Ok(descriptor)
}


#[cfg(any(test, target_arch = "wasm32"))]
fn parse_active_store_owners(answer: &str) -> Result<std::collections::BTreeSet<String>, String> {
    let owners: Vec<String> = serde_json::from_str(answer).map_err(|error| format!("browser Store owner protection: {error}"))?;
    if owners.len() > 4096 || owners.iter().any(|id| id.is_empty() || id.len() > 256) { return Err("browser Store owner protection returned an invalid roster".into()); }
    let unique: std::collections::BTreeSet<_> = owners.iter().cloned().collect();
    if unique.len() != owners.len() { return Err("browser Store owner protection returned duplicate owners".into()); }
    Ok(unique)
}

#[cfg(test)]
mod browser_store_owner_tests {
    #[test]
    fn active_owner_roster_matches_portable_cases() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧪️active-store-owners.json")).unwrap();
        for case in cases {
            assert_eq!(super::parse_active_store_owners(&case["owners"].to_string()).is_ok(), case["valid"].as_bool().unwrap(), "{}", case["name"]);
        }
        assert!(super::parse_active_store_owners(&serde_json::to_string(&vec!["a"; 4097]).unwrap()).is_err());
        assert!(super::parse_active_store_owners(&serde_json::to_string(&vec!["a".repeat(257)]).unwrap()).is_err());
    }
}
