//! 🛡️ Public action wire limits, envelope validation and addressed action admission.

use semio_plugin_decl_app::ArtifactApp;
use semio_framework::{Fault, FaultFrom};
use semio_framework_value::{FromValue, ToValue};
use semio_plugin_reactor_lifecycle::life_app_cell::{HostInstanceGuard, RuntimeAppCell};
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_plugin_program::PluginProgram;
use semio_plugin_reactor_lifecycle::life_instance_registry::{PluginRuntime, RuntimeInstanceRegistry};
use serde_json::Value;
use semio_plugin_reactor_app::app_runtime_helpers::plugin_internal_fault;
// 🚫️async: E1-adjacent pure lookup consumed by `with_instances_mut`'s sync callback
// (`FnOnce(&mut Vec<AppInstance>) -> Result<R, Fault>`, itself required sync by the
// single-threaded `RefCell::borrow_mut` reentrancy guard) — see R9.
#[doc(hidden)]
pub fn find_instance<'a, PA: PluginApp>(list: &'a RuntimeInstanceRegistry<std::sync::Arc<RuntimeAppCell<PA>>>, instance_id: u32) -> Result<HostInstanceGuard<'a, PA>, Fault> {
    let cell = list.get(instance_id).ok_or_else(|| plugin_internal_fault(format!("unknown instance: {instance_id}")))?;
    cell.host_instance().ok_or_else(|| plugin_internal_fault(format!("instance busy or poisoned: {instance_id}")))
}
#[doc(hidden)]
pub fn runtime_instance_cell<PA: PluginApp>(runtime: &PluginRuntime<PA>, instance_id: u32) -> Result<std::sync::Arc<RuntimeAppCell<PA>>, Fault> {
    runtime.instances.try_borrow().map_err(|_| plugin_internal_fault("runtime instance authority is busy"))?.get(instance_id).cloned().ok_or_else(|| plugin_internal_fault(format!("unknown instance: {instance_id}")))
}

/// 🪪️ Lends the exact live cell without cloning its ownership before admission.
pub fn with_runtime_instance_cell<PA: PluginApp, R>(runtime: &PluginRuntime<PA>, instance_id: u32, body: impl FnOnce(&std::sync::Arc<RuntimeAppCell<PA>>) -> R) -> Result<R, Fault> {
    let instances = runtime.instances.try_borrow().map_err(|_| plugin_internal_fault("runtime instance authority is busy"))?;
    let cell = instances.get(instance_id).ok_or_else(|| plugin_internal_fault(format!("unknown instance: {instance_id}")))?;
    Ok(body(cell))
}

/// 🪪️ An unpublished guest-local observation; it must be paired with the host session before use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuestDocumentWitness {
    pub lifetime: semio_framework::kernel::ActorInstanceLifetime,
    pub incarnation: u64,
    pub generation: u64,
}

impl GuestDocumentWitness {
    /// 📦️ Projects the captured observation into the bounded command schema without issuing host authority.
    pub fn into_expected(self) -> semio_framework::kernel::ExpectedDocumentWitness {
        semio_framework::kernel::ExpectedDocumentWitness { version: 1, lifetime: self.lifetime, incarnation: self.incarnation, generation: self.generation }
    }
}

fn witness_owner_matches(
    lifetime: semio_framework::kernel::ActorInstanceLifetime,
    owner_lifetime: semio_framework::kernel::ActorInstanceLifetime,
    instance: u32,
    owner_allocation: usize,
    current_allocation: usize,
    live: bool,
) -> bool {
    live && lifetime.is_valid() && lifetime == owner_lifetime && lifetime.instance_id == instance && owner_allocation != 0 && owner_allocation == current_allocation
}

#[cfg(test)]
fn witness_if_owned(
    lifetime: semio_framework::kernel::ActorInstanceLifetime,
    owner_lifetime: semio_framework::kernel::ActorInstanceLifetime,
    instance: u32,
    owner_allocation: usize,
    current_allocation: usize,
    live: bool,
    read: impl FnOnce() -> Option<(u64, u64)>,
) -> Option<GuestDocumentWitness> {
    if !witness_owner_matches(lifetime, owner_lifetime, instance, owner_allocation, current_allocation, live) {
        return None;
    }
    read().map(|(incarnation, generation)| GuestDocumentWitness { lifetime, incarnation, generation })
}

/// 🔐️ Reads an observation and document witness under the same live lifecycle and app guard.
#[doc(hidden)]
pub fn capture_guest_document_observation<PA: PluginApp, T>(runtime: &PluginRuntime<PA>, instance_id: u32, observe: impl FnOnce(&PA) -> Result<T, Fault>) -> Result<(T, GuestDocumentWitness), Fault> {
    let lifetimes = runtime.guest_lifetimes.try_borrow().map_err(|_| plugin_internal_fault("lifecycle authority is busy"))?;
    let slot = lifetimes.get(instance_id).ok_or_else(|| plugin_internal_fault("guest lifecycle is absent"))?;
    let owner = slot.cell.owner().ok_or_else(|| plugin_internal_fault("guest lifecycle has no captured owner"))?;
    let key = owner.key();
    let instances = runtime.instances.try_borrow().map_err(|_| plugin_internal_fault("runtime instance authority is busy"))?;
    let cell = instances.get(instance_id).ok_or_else(|| plugin_internal_fault("guest instance is absent"))?;
    if !witness_owner_matches(slot.cell.lifetime(), key.lifetime, instance_id, key.allocation, std::sync::Arc::as_ptr(cell).cast::<()>() as usize, slot.cell.is_live()) {
        return Err(plugin_internal_fault("guest lifecycle owner changed"));
    }
    let instance = cell.host_instance().ok_or_else(|| plugin_internal_fault("guest instance is busy"))?;
    let (incarnation, generation) = instance.app.document_witness_state().ok_or_else(|| plugin_internal_fault("guest document witness unavailable"))?;
    let observation = observe(&instance.app)?;
    Ok((observation, GuestDocumentWitness { lifetime: slot.cell.lifetime(), incarnation, generation }))
}

/// 🪪️ Captures the same bounded guest witness without an additional observation.
#[doc(hidden)]
pub fn capture_guest_document_witness<PA: PluginApp>(runtime: &PluginRuntime<PA>, instance_id: u32) -> Result<GuestDocumentWitness, Fault> {
    capture_guest_document_observation(runtime, instance_id, |_| Ok(())).map(|(_, witness)| witness)
}

fn admit_if_witness_matches<R, E: From<Fault>>(current: GuestDocumentWitness, expected: GuestDocumentWitness, admit: impl FnOnce() -> Result<R, E>) -> Result<R, E> {
    if current != expected {
        return Err(E::from(plugin_internal_fault("guest document witness changed before command admission")));
    }
    admit()
}

/// 🛂️ Compares and executes one synchronous admission step while the same live app remains exclusively owned.
#[doc(hidden)]
pub fn with_witnessed_guest_admission<PA: PluginApp, R, E: From<Fault>>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    expected: GuestDocumentWitness,
    admit: impl FnOnce(&mut PA) -> Result<R, E>,
) -> Result<R, E> {
    let lifetimes = runtime.guest_lifetimes.try_borrow().map_err(|_| E::from(plugin_internal_fault("lifecycle authority is busy")))?;
    let slot = lifetimes.get(instance_id).ok_or_else(|| E::from(plugin_internal_fault("guest lifecycle is absent")))?;
    let owner = slot.cell.owner().ok_or_else(|| E::from(plugin_internal_fault("guest lifecycle has no captured owner")))?;
    let key = owner.key();
    let instances = runtime.instances.try_borrow().map_err(|_| E::from(plugin_internal_fault("runtime instance authority is busy")))?;
    let cell = instances.get(instance_id).ok_or_else(|| E::from(plugin_internal_fault("guest instance is absent")))?;
    if !witness_owner_matches(slot.cell.lifetime(), key.lifetime, instance_id, key.allocation, std::sync::Arc::as_ptr(cell).cast::<()>() as usize, slot.cell.is_live()) {
        return Err(E::from(plugin_internal_fault("guest lifecycle owner changed")));
    }
    let mut instance = cell.host_instance().ok_or_else(|| E::from(plugin_internal_fault("guest instance is busy")))?;
    let (incarnation, generation) = instance.app.document_witness_state().ok_or_else(|| E::from(plugin_internal_fault("guest document witness is unavailable")))?;
    let current = GuestDocumentWitness { lifetime: slot.cell.lifetime(), incarnation, generation };
    admit_if_witness_matches(current, expected, || admit(&mut instance.app))
}

#[cfg(test)]
mod document_witness_tests {
    use super::*;

    #[test]
    fn exact_allocation_and_live_lifetime_gate_incarnation() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("witness-cases.json")).unwrap();
        let lifetime: semio_framework::kernel::ActorInstanceLifetime = serde_json::from_value(fixture["lifetime"].clone()).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let incarnation = row["incarnation"].as_str().map(|text| text.parse().unwrap());
            let generation = row["generation"].as_str().map(|text| text.parse().unwrap());
            let actual = witness_if_owned(lifetime, lifetime, row["request"].as_u64().unwrap() as u32, row["ownerAllocation"].as_u64().unwrap() as usize, row["allocation"].as_u64().unwrap() as usize, row["live"].as_bool().unwrap(), || incarnation.zip(generation));
            assert_eq!(actual.is_some(), row["accept"].as_bool().unwrap(), "{}", row["name"]);
            if let Some(actual) = actual { assert_eq!(actual, GuestDocumentWitness { lifetime, incarnation: incarnation.unwrap(), generation: generation.unwrap() }); }
        }
        let different = semio_framework::kernel::ActorInstanceLifetime { guest_lifetime: lifetime.guest_lifetime + 1, ..lifetime };
        let consulted = std::cell::Cell::new(false);
        assert!(witness_if_owned(lifetime, different, lifetime.instance_id, 11, 11, true, || { consulted.set(true); Some((0, 0)) }).is_none());
        assert!(!consulted.get());
    }

    #[test]
    fn stale_witness_never_calls_admission() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("witness-admission.json")).unwrap();
        let lifetime: semio_framework::kernel::ActorInstanceLifetime = serde_json::from_value(fixture["expected"]["lifetime"].clone()).unwrap();
        let expected = GuestDocumentWitness { lifetime, incarnation: fixture["expected"]["incarnation"].as_str().unwrap().parse().unwrap(), generation: fixture["expected"]["generation"].as_str().unwrap().parse().unwrap() };
        for row in fixture["cases"].as_array().unwrap() {
            let current = GuestDocumentWitness {
                lifetime: semio_framework::kernel::ActorInstanceLifetime {
                    activation_generation: row["activation"].as_str().unwrap().parse().unwrap(),
                    instance_id: row["instance"].as_u64().unwrap() as u32,
                    guest_lifetime: row["guest"].as_str().unwrap().parse().unwrap(),
                },
                incarnation: row["incarnation"].as_str().unwrap().parse().unwrap(),
                generation: row["generation"].as_str().unwrap().parse().unwrap(),
            };
            let called = std::cell::Cell::new(false);
            let result = admit_if_witness_matches(current, expected, || { called.set(true); Ok::<_, Fault>(()) });
            assert_eq!(result.is_ok(), row["admit"].as_bool().unwrap(), "{}", row["name"]);
            assert_eq!(called.get(), result.is_ok(), "{}", row["name"]);
        }
    }

    #[test]
    fn pending_admission_cannot_reuse_a_stale_witness_on_its_next_step() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("witness-admission.json")).unwrap();
        let lifetime: semio_framework::kernel::ActorInstanceLifetime = serde_json::from_value(fixture["expected"]["lifetime"].clone()).unwrap();
        let expected = GuestDocumentWitness { lifetime, incarnation: fixture["expected"]["incarnation"].as_str().unwrap().parse().unwrap(), generation: fixture["expected"]["generation"].as_str().unwrap().parse().unwrap() };
        let steps = std::cell::Cell::new(0);
        let pending = admit_if_witness_matches(expected, expected, || { steps.set(steps.get() + 1); Ok::<_, Fault>(None::<()>) }).unwrap();
        assert!(pending.is_none());
        let replaced = GuestDocumentWitness { incarnation: expected.incarnation + 1, ..expected };
        assert!(admit_if_witness_matches(replaced, expected, || { steps.set(steps.get() + 1); Ok::<_, Fault>(()) }).is_err());
        assert_eq!(steps.get(), 1);
    }
}
/// 📏️ The ONE public invocation envelope, read off the language-neutral contract
/// (`🛂️manifest/🎛️public-invocation/🧬️schema/🔣️.json`). `MAX_PUBLIC_ACTION_STRING_BYTES` is
/// checked BEFORE the addressed tool's own `max_raw_wire_bytes`, so no tool contract can widen
/// it. `setContributions` is the host pack crossing: it keeps the body cap and skips the per-string
/// cap so one scoped contributions pack can land without 4 KiB paging
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
#[doc(hidden)]
pub const MAX_PUBLIC_ACTION_BODY_BYTES: usize = semio_framework::PUBLIC_INVOCATION_BODY_BYTES;
#[doc(hidden)]
pub const MAX_PUBLIC_ACTION_STRING_BYTES: usize = semio_framework::PUBLIC_INVOCATION_STRING_BYTES;
const MAX_PUBLIC_ACTION_DEPTH: usize = semio_framework::PUBLIC_INVOCATION_DEPTH;
const HOST_CONTRIBUTIONS_PACK_COMMAND_ID: &str = "setContributions";
fn dff_interactive_wire_limit(owner: semio_plugin_decl_app::tool_contract::ToolOwnerWitness, runtime_controller_id: &str, addressed_controller_id: &str, command_id: &str, app_contracts: &[semio_plugin_decl_app::tool_contract::ArtifactToolPublicContract]) -> Result<Option<usize>, Fault> {
    let registration = app_contracts.iter().find(|registration| registration.controller_id == addressed_controller_id && registration.tool_id == command_id);
    match registration {
        Some(registration) if runtime_controller_id == addressed_controller_id && registration.owner == owner && !registration.schema_id.is_empty() => Ok(Some(registration.max_raw_wire_bytes)),
        Some(_) => Err(plugin_internal_fault("addressed app-owned tool is not owned by the live app type/controller")),
        None => Ok(None),
    }
}
fn dff_invocation_wire_limit(body: &str, identifier_key: &str, label: &str, owner: semio_plugin_decl_app::tool_contract::ToolOwnerWitness, runtime_controller_id: &str, app_contracts: &[semio_plugin_decl_app::tool_contract::ArtifactToolPublicContract]) -> Result<Option<usize>, Fault> {
    let bytes = body.as_bytes();
    let mut cursor = 0usize;
    let mut depth = 0usize;
    let mut address_depth = None;
    let mut pending_address_start = None;
    let mut identifier_seen = false;
    let mut controller_seen = false;
    let mut selected_identifier = None;
    let mut selected_controller = None;
    while cursor < bytes.len() {
        match bytes[cursor] {
            b'{' => {
                depth = depth.saturating_add(1);
                if pending_address_start == Some(cursor) {
                    address_depth = Some(depth);
                    pending_address_start = None;
                }
                cursor += 1;
            }
            b'}' => {
                if address_depth == Some(depth) {
                    address_depth = None;
                }
                depth = depth.saturating_sub(1);
                cursor += 1;
            }
            b'"' => {
                let key_start = cursor + 1;
                cursor = key_start;
                let mut escaped = false;
                while cursor < bytes.len() && bytes[cursor] != b'"' {
                    if bytes[cursor] == b'\\' {
                        escaped = true;
                        cursor = cursor.saturating_add(1);
                    }
                    cursor = cursor.saturating_add(1);
                }
                if cursor >= bytes.len() {
                    return Err(plugin_internal_fault(format!("{label} contains an unterminated string")));
                }
                let key_end = cursor;
                cursor += 1;
                let mut value_cursor = cursor;
                while value_cursor < bytes.len() && bytes[value_cursor].is_ascii_whitespace() {
                    value_cursor += 1;
                }
                if bytes.get(value_cursor) != Some(&b':') {
                    continue;
                }
                if escaped && (depth == 1 || address_depth.is_some_and(|start| depth >= start)) {
                    return Err(plugin_internal_fault(format!("{label} address keys must be plain bounded identifiers")));
                }
                value_cursor += 1;
                while value_cursor < bytes.len() && bytes[value_cursor].is_ascii_whitespace() {
                    value_cursor += 1;
                }
                let key = &body[key_start..key_end];
                if depth == 1 && key == "address" {
                    if bytes.get(value_cursor) != Some(&b'{') {
                        return Err(plugin_internal_fault(format!("{label} address must be an object")));
                    }
                    pending_address_start = Some(value_cursor);
                } else if address_depth == Some(depth) && key == identifier_key {
                    if identifier_seen {
                        return Err(plugin_internal_fault(format!("{label} address contains a duplicate {identifier_key}")));
                    }
                    identifier_seen = true;
                    if bytes.get(value_cursor) != Some(&b'"') {
                        return Err(plugin_internal_fault(format!("{identifier_key} must be a plain bounded string")));
                    }
                    let value_start = value_cursor + 1;
                    value_cursor = value_start;
                    let mut value_escaped = false;
                    while value_cursor < bytes.len() && bytes[value_cursor] != b'"' {
                        if bytes[value_cursor] == b'\\' {
                            value_escaped = true;
                            value_cursor = value_cursor.saturating_add(1);
                        }
                        value_cursor = value_cursor.saturating_add(1);
                    }
                    if value_cursor >= bytes.len() || value_escaped {
                        return Err(plugin_internal_fault(format!("{identifier_key} must be an unescaped bounded identifier")));
                    }
                    selected_identifier = Some(&body[value_start..value_cursor]);
                } else if address_depth.is_some_and(|start| depth >= start) && key == "appId" {
                    if controller_seen {
                        return Err(plugin_internal_fault(format!("{label} address contains a duplicate appId")));
                    }
                    controller_seen = true;
                    if bytes.get(value_cursor) != Some(&b'"') {
                        return Err(plugin_internal_fault("appId must be a plain bounded string"));
                    }
                    let value_start = value_cursor + 1;
                    value_cursor = value_start;
                    let mut value_escaped = false;
                    while value_cursor < bytes.len() && bytes[value_cursor] != b'"' {
                        if bytes[value_cursor] == b'\\' {
                            value_escaped = true;
                            value_cursor = value_cursor.saturating_add(1);
                        }
                        value_cursor = value_cursor.saturating_add(1);
                    }
                    if value_cursor >= bytes.len() || value_escaped {
                        return Err(plugin_internal_fault("appId must be an unescaped bounded identifier"));
                    }
                    selected_controller = Some(&body[value_start..value_cursor]);
                }
            }
            _ => cursor += 1,
        }
    }
    match selected_controller.zip(selected_identifier) {
        Some((addressed_controller_id, command_id)) => dff_interactive_wire_limit(owner, runtime_controller_id, addressed_controller_id, command_id, app_contracts),
        None => Ok(None),
    }
}
fn public_address_command_id(body: &str) -> Option<String> {
    serde_json::from_str::<Value>(body).ok()?.get("address")?.get("commandId")?.as_str().map(str::to_owned)
}
fn validate_public_json_envelope(body: &str, label: &str) -> Result<(), Fault> {
    validate_public_json_envelope_with(body, label, true)
}
#[doc(hidden)]
pub fn validate_public_command_json(body: &str) -> Result<(), Fault> {
    let cap_strings = public_address_command_id(body).as_deref() != Some(HOST_CONTRIBUTIONS_PACK_COMMAND_ID);
    validate_public_json_envelope_with(body, "command", cap_strings)
}
fn validate_public_json_envelope_with(body: &str, label: &str, cap_strings: bool) -> Result<(), Fault> {
    if body.len() > MAX_PUBLIC_ACTION_BODY_BYTES {
        return Err(plugin_internal_fault(format!("{label} exceeds the bounded public action body")));
    }
    let mut depth = 0usize;
    let mut string_bytes = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    for byte in body.bytes() {
        if in_string {
            if escaped {
                escaped = false;
                string_bytes = string_bytes.saturating_add(1);
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            } else {
                string_bytes = string_bytes.saturating_add(1);
            }
            if cap_strings && string_bytes > MAX_PUBLIC_ACTION_STRING_BYTES {
                return Err(plugin_internal_fault(format!("{label} contains an oversized string")));
            }
            continue;
        }
        match byte {
            b'"' => {
                in_string = true;
                string_bytes = 0;
            }
            b'{' | b'[' => {
                depth = depth.saturating_add(1);
                if depth > MAX_PUBLIC_ACTION_DEPTH {
                    return Err(plugin_internal_fault(format!("{label} exceeds the bounded nesting depth")));
                }
            }
            b'}' | b']' if depth == 0 => return Err(plugin_internal_fault(format!("{label} closes outside its envelope"))),
            b'}' | b']' => depth -= 1,
            _ => {}
        }
    }
    if in_string || escaped || depth != 0 {
        return Err(plugin_internal_fault(format!("{label} is structurally incomplete")));
    }
    Ok(())
}
#[doc(hidden)]
pub fn validate_public_action_envelope(body: &str, owner: semio_plugin_decl_app::tool_contract::ToolOwnerWitness, runtime_controller_id: &str, app_contracts: &[semio_plugin_decl_app::tool_contract::ArtifactToolPublicContract]) -> Result<(), Fault> {
    validate_public_json_envelope(body, "action")?;
    if let Some(limit) = dff_invocation_wire_limit(body, "actionId", "action", owner, runtime_controller_id, app_contracts)? {
        if body.len() > limit {
            return Err(plugin_internal_fault("interactive Draw/Flow/Forms action exceeds its command-specific wire bound"));
        }
    }
    Ok(())
}
#[doc(hidden)]
pub fn validate_public_command_envelope(body: &str, owner: semio_plugin_decl_app::tool_contract::ToolOwnerWitness, runtime_controller_id: &str, app_contracts: &[semio_plugin_decl_app::tool_contract::ArtifactToolPublicContract]) -> Result<(), Fault> {
    validate_public_command_json(body)?;
    if let Some(limit) = dff_invocation_wire_limit(body, "commandId", "command", owner, runtime_controller_id, app_contracts)? {
        if body.len() > limit {
            return Err(plugin_internal_fault("interactive Draw/Flow/Forms command exceeds its command-specific wire bound"));
        }
    }
    Ok(())
}
fn debug_action_dispatch_branch(action_id: &str) -> &'static str {
    if !semio_plugin_job::reserved_jobs::is_framework_reserved_action_id(action_id) {
        "catalog"
    } else if matches!(action_id, "copy" | "cut" | "paste") {
        "clipboard-instack"
        } else if semio_plugin_job::lifted_job::is_tool_run_action_id(action_id) || semio_plugin_decl_app::is_time_travel_action_id(action_id) || action_id == semio_plugin_operation::CANCEL_TYPED_OPERATION_ACTION_ID || action_id == semio_framework::kernel::BEGIN_FILE_IMPORT_STAGING_ACTION_ID || action_id == semio_framework::kernel::CANCEL_FILE_IMPORT_STAGING_ACTION_ID || action_id == semio_framework::HOST_EVENT_ACTION_ID {
        "host-driven"
    } else {
        "spawn-admit"
    }
}
/// 🏃️ Drives a self-waking guest future to completion inside one wasm poll. `resolve_ready`
/// samples once; framework-reserved routes yield through `plugin_job_yield_once` before their
/// commit, so a single poll would drop the job and the host would see `command-complete` without
/// `commit_framework_history_route`.
pub fn drive_self_waking_ready<F: std::future::Future>(fut: F) -> F::Output {
    use std::task::{Context, Poll, Waker};
    let waker = Waker::noop();
    let mut cx = Context::from_waker(&waker);
    let mut fut = std::pin::pin!(fut);
    for _ in 0..1_048_576usize {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(value) => return value,
            Poll::Pending => {}
        }
    }
    panic!("drive_self_waking_ready: exceeded the self-wake bound");
}
