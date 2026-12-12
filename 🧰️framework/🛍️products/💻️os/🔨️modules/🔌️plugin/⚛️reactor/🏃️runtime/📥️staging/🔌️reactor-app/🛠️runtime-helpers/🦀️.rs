//! 🛠️ Small runtime helpers the instance family names: turn grants, render section, addressed view, internal fault.

/// 📬️ Decodes a resumed task's exact operation wire with the registered lane's native codec.
pub fn decode_task_emission_lane<T: ::protocol::OpBinary>(bytes: &[u8]) -> Result<Vec<T>, Fault> {
    let op_bytes_list = protocol::decode_ops_vec(bytes).map_err(|error| semio_framework::FaultFrom::into_fault(error))?;
    let mut decoded = Vec::with_capacity(op_bytes_list.len());
    for op_bytes in op_bytes_list.iter() {
        decoded.push(<T as ::protocol::OpBinary>::decode_op(op_bytes).map_err(|error| semio_framework::FaultFrom::into_fault(error))?);
    }
    Ok(decoded)
}


use semio_plugin_decl_app::ArtifactApp;
use std::sync::atomic::AtomicU64;
use semio_ui_runtime::ComponentTree;
use semio_framework::{Fault, FaultCode, FaultFrom, FaultOrigin, ViewModel};
use semio_framework_value::{FromValue, ToValue};
use std::collections::HashMap;
use crate::PluginApp;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
use serde::Serialize;
// 🚫️async: E1 pure error constructor consumed pervasively by sync closures
// (`.map_err`/`.ok_or_else`) — see R9.
#[doc(hidden)]
pub fn plugin_internal_fault(message: impl Into<String>) -> Fault {
    Fault::new(FaultOrigin::Plugin, FaultCode::new("plugin.internal"), message)
}
std::thread_local! { static MAINTENANCE_STARVED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
/// 🥀️ Marks the current maintenance step as starved (yielded, unfunded or reserve-skipped) rather than fruitless.
pub fn maintenance_starved_mark() {
    MAINTENANCE_STARVED.with(|starved| starved.set(true));
}
/// 🫗️ Reads and clears the starvation mark the last maintenance step left on this thread.
pub fn maintenance_starved_take() -> bool {
    MAINTENANCE_STARVED.with(|starved| starved.replace(false))
}
#[doc(hidden)]
pub fn debug_runtime_line(line: impl std::fmt::Display) {
    if semio_framework_trace::runtime_diagnostics_enabled() {
        eprintln!("{line}");
    }
}
#[doc(hidden)]
pub fn addressed_action_view<'a>(view: &'a ViewModel, address: &semio_framework::manifest::ActionAddress) -> Result<&'a ViewModel, Fault> {
    if view.window_id.as_deref()!=Some(address.window_instance_id.as_str())||!view.window_instances.iter().any(|window|window.id==address.window_instance_id&&window.window_kind_id==address.window_kind_id){return Err(plugin_internal_fault("addressed action requires its actual admitted window view"));}
    if view.active_window_kind_id.as_deref() != Some(address.window_kind_id.as_str()) {
        return Err(plugin_internal_fault(format!("action window instance {} has a different kind than {}", address.window_instance_id, address.window_kind_id)));
    }
    Ok(view)
}
/// 🎯️ Window projection for a catalog action, or the unprojected view for a framework-reserved verb.
/// Retained actor ingress (`AppCommand::Command`) uses this rule so undo/redo
/// reach `dispatch_framework_reserved_action` when the chrome addresses a window that does not
/// declare the verb (or is absent from `window_instances`).
#[doc(hidden)]
pub fn admit_addressed_action_view<'a>(view: &'a ViewModel, address: &semio_framework::manifest::ActionAddress) -> Result<&'a ViewModel, Fault> {
    match addressed_action_view(view, address) {
        Ok(projected) => Ok(projected),
        Err(_) if semio_plugin_job::reserved_jobs::is_framework_reserved_action_id(&address.action_id) => Ok(view),
        Err(fault) => Err(fault),
    }
}
// 🧬️ SEMANTIC-UI-CONTRACT-AND-RENDERER-FAMILY (`sdk-flip`, 26/08/20): return type flipped from
// `UiNode` to `ui_runtime::ComponentTree`, matching `PluginApp::render`/`ArtifactApp::render` —
// this is the exact boundary `⚛️reactor/🦀️.rs`'s `poll()` calls into before handing the
// tree to `PatchTracker::diff`.
/// 🧩️ Canonical JSON of one reserved refresh section — key-ordered through a `BTreeMap` because the
/// accessors return `HashMap`s whose iteration order would otherwise change the retained text
/// leaves (and therefore the surface hash) on every render without the section itself changing.
// 🚫️async: E1 pure serialization consumed synchronously by `plugin_render_section` — see R9.
#[doc(hidden)]
pub fn canonical_section_json<T: Serialize>(section: &HashMap<String, T>) -> String {
    let ordered: std::collections::BTreeMap<&str, &T> = section.iter().map(|(key, value)| (key.as_str(), value)).collect();
    serde_json::to_string(&ordered).unwrap_or_else(|_| String::from("{}"))
}
/// 🧩️ Renders one reserved section surface. A section body key never reaches `PluginApp::render`:
/// it names the object-safe accessor (`window_engagements`/`window_measures`/`tool_measures`/
/// `app_catalogue_json`) whose
/// canonical JSON `crate::app::section_component_tree` carries as retained text leaves, so the
/// shell's `SET_WINDOW_MEASURES_BY_WINDOW_ID`/`SET_TOOL_MEASURES_BY_TOOL_ID`/
/// `SET_WINDOW_ENGAGEMENTS_BY_WINDOW_ID` reducers receive the same shapes the deleted JSON
/// `refreshUi` wire produced.
/// 🛍️ App-STATIC and view-independent: the catalogue is the app's own registered operator set,
/// already canonical JSON authored by the app, so it needs neither `view_state` nor the
/// `HashMap` key-ordering pass the three window-scoped sections above go through.
#[doc(hidden)]
pub async fn original_render_section<PA: PluginApp>(app: &mut PA, section: semio_framework::UiRefreshSection, view_state: &ViewModel) -> Result<ComponentTree, Fault> {
    let payload = match section {
        semio_framework::UiRefreshSection::Engagements => canonical_section_json(&app.window_engagements(view_state).await),
        semio_framework::UiRefreshSection::Measures => canonical_section_json(&app.window_measures(view_state).await),
        semio_framework::UiRefreshSection::Tools => canonical_section_json(&app.tool_measures(view_state).await),
        semio_framework::UiRefreshSection::Catalogue => app.app_catalogue_json().await,
    };
    semio_plugin_window_transient::section_component_tree(section, &payload).map_err(|error| plugin_internal_fault(error.to_string()))
}

/// 🧾️ What one host turn still owns after its units spent `spent`: every consumed axis shrinks, nesting depth is not consumed.
#[doc(hidden)]
pub fn remaining_plugin_turn_grant(turn:RetainedCloneGrant,spent:RetainedCloneProgress)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:turn.maximum_items.saturating_sub(spent.copied_items),maximum_copy_bytes:turn.maximum_copy_bytes.saturating_sub(spent.copied_bytes),maximum_capacity_bytes:turn.maximum_capacity_bytes.saturating_sub(spent.retained_capacity_bytes),maximum_release_bytes:turn.maximum_release_bytes.saturating_sub(spent.released_bytes),maximum_depth:turn.maximum_depth}}

/// 🐞️ `[TRACE]` last maintenance stage entered — temporary, ticket 26/09/02/PUZZLE-3D-END-TO-END.
pub static LAST_MAINTENANCE_STAGE: AtomicU64 = AtomicU64::new(0);

/// 🔬️ What one maintenance ladder unit spent: steps taken and the retained copying they paid, summed per unit trace id.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MaintenanceUnitCost {
    pub steps: u64,
    pub copied_bytes: usize,
    pub copied_items: usize,
}

const MAINTENANCE_UNIT_COST_SLOTS: usize = 128;

thread_local! {
    static MAINTENANCE_UNIT_COSTS: std::cell::RefCell<[MaintenanceUnitCost; MAINTENANCE_UNIT_COST_SLOTS]> = const { std::cell::RefCell::new([MaintenanceUnitCost { steps: 0, copied_bytes: 0, copied_items: 0 }; MAINTENANCE_UNIT_COST_SLOTS]) };
}

/// 🔬️ Books one maintenance unit step under its ladder trace id; a counter bump, no clock and no allocation.
#[doc(hidden)]
pub fn note_maintenance_unit(unit: u64, before: RetainedCloneProgress, after: RetainedCloneProgress) {
    MAINTENANCE_UNIT_COSTS.with(|costs| {
        let mut costs = costs.borrow_mut();
        let slot = &mut costs[(unit as usize).min(MAINTENANCE_UNIT_COST_SLOTS - 1)];
        slot.steps += 1;
        slot.copied_bytes += after.copied_bytes.saturating_sub(before.copied_bytes);
        slot.copied_items += after.copied_items.saturating_sub(before.copied_items);
    });
}

/// 🔬️ Drains the per-unit maintenance cost table of this thread, busiest unit first.
#[doc(hidden)]
pub fn take_maintenance_unit_costs() -> Vec<(u64, MaintenanceUnitCost)> {
    let mut taken: Vec<(u64, MaintenanceUnitCost)> = MAINTENANCE_UNIT_COSTS.with(|costs| std::mem::replace(&mut *costs.borrow_mut(), [MaintenanceUnitCost::default(); MAINTENANCE_UNIT_COST_SLOTS]).into_iter().enumerate().filter(|(_, cost)| cost.steps != 0).map(|(unit, cost)| (unit as u64, cost)).collect());
    taken.sort_by_key(|(_, cost)| std::cmp::Reverse(cost.copied_bytes));
    taken
}
