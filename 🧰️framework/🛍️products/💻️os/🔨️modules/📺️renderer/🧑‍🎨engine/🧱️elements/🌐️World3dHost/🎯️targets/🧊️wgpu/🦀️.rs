//! ⌨️ Keyboard navigation for opt-in World3d grid selections.
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use semio_ui_declaration::{layout::ActionDescriptor, ui::UiComponentSceneNode};
use serde_json::{json, Value};

#[derive(Clone)]
pub struct GridItem { pub target: String, pub label: String, pub granularity: Option<String> }
#[derive(Default)]
struct GridCursor { source: String, items: Vec<GridItem>, index: usize, active: bool }
thread_local! { static CURSORS: RefCell<HashMap<String, GridCursor>> = RefCell::new(HashMap::new()); }

/// 🧮️ Distinct enabled interaction targets in authored instance order.
pub fn items(source: &str) -> Vec<GridItem> {
    let mut seen = HashSet::new();
    serde_json::from_str::<Vec<Value>>(source).unwrap_or_default().into_iter().filter_map(|row| {
        if row.get("disabled").and_then(Value::as_bool) == Some(true) || row.get("provisional").and_then(Value::as_bool) == Some(true) { return None; }
        let id = row.get("id")?.as_str()?;
        let target = row.get("interactionId").and_then(Value::as_str).unwrap_or(id);
        if !seen.insert(target.to_owned()) { return None; }
        Some(GridItem { target: target.to_owned(), label: row.get("label").and_then(Value::as_str).filter(|s| !s.is_empty()).unwrap_or(target).to_owned(), granularity: row.get("interactionGranularityId").and_then(Value::as_str).map(str::to_owned) })
    }).collect()
}

/// 🧭️ Applies the same clamped row and column steps as the React grid.
pub fn move_index(index: usize, count: usize, key: &str) -> Option<usize> {
    if count == 0 { return None; }
    let index = index.min(count - 1);
    let columns = (count as f64).sqrt().ceil() as usize;
    Some(match key { "Home" => 0, "End" => count - 1, "ArrowLeft" => index.saturating_sub(1), "ArrowRight" => (index + 1).min(count - 1), "ArrowUp" => index.saturating_sub(columns), "ArrowDown" => index.saturating_add(columns).min(count - 1), _ => return None })
}

/// 🔀️ Resolves the same selection merge vocabulary as pointer selection.
pub fn merge_mode(configured: Option<&str>, shift: bool, subtract: bool) -> &str {
    match configured { Some(mode) if mode != "replace" => mode, _ if shift && subtract => "invertive", _ if shift => "additive", _ if subtract => "subtractive", _ => "replace" }
}

/// 🔦️ Restores a focused grid cursor without changing the selected target.
pub fn focus(scene: &UiComponentSceneNode) {
    let Some(world) = scene.world_3d.as_ref().filter(|world| world.keyboard_grid_interactive()) else { return; };
    CURSORS.with(|c| {
        let mut cursors = c.borrow_mut();
        if !cursors.contains_key(&scene.host_id) && cursors.len() >= 256 { return; }
        let cursor = cursors.entry(scene.host_id.clone()).or_default();
        if cursor.source != world.instances_json { cursor.items = items(&world.instances_json); cursor.source.clone_from(&world.instances_json); }
        cursor.index = cursor.index.min(cursor.items.len().saturating_sub(1));
        cursor.active = !cursor.items.is_empty();
    });
}

/// 🌙️ Hides the local cursor while retaining its position for the next focus.
pub fn blur(host_id: &str) { CURSORS.with(|c| { if let Some(cursor) = c.borrow_mut().get_mut(host_id) { cursor.active = false; } }); }

/// 🧹️ Retires a surface cursor with its mounted scene.
pub fn retire(host_id: &str) { CURSORS.with(|c| { c.borrow_mut().remove(host_id); }); }

/// 📣️ Localized current target for a polite native accessibility status.
pub fn announcement(host_id: &str, scene: &UiComponentSceneNode, german: bool) -> Option<String> {
    CURSORS.with(|c| {
        let cursors = c.borrow();
        let cursor = cursors.get(host_id)?;
        if !cursor.active { return None; }
        let item = cursor.items.get(cursor.index.min(cursor.items.len().saturating_sub(1)))?;
        let world = scene.world_3d.as_ref().filter(|world| world.keyboard_grid_interactive())?;
        let selection: Value = serde_json::from_str(&world.selection_json).ok()?;
        let selected = selection.get("ids").and_then(Value::as_array).is_some_and(|ids| ids.iter().any(|id| id.as_str() == Some(item.target.as_str())));
        Some(format!("{} ({}/{}){}", item.label, cursor.index + 1, cursor.items.len(), if selected { if german { " — ausgewählt" } else { " — selected" } } else { "" }))
    })
}

/// 🎯️ Offers a focused key to an opted-in scene and publishes its existing interaction action.
pub fn key_into(scene: &UiComponentSceneNode, key: &str, shift: bool, ctrl: bool, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    if !scene.presence.visible() || scene.presence.state == semio_ui_declaration::ui::UiState::Disabled { return Ok(false); }
    let Some(world) = scene.world_3d.as_ref() else { return Ok(false); };
    let selection: Value = serde_json::from_str(&world.selection_json).unwrap_or(Value::Null);
    if !world.keyboard_grid_interactive() { return Ok(false); }
    if !matches!(key, "Home" | "End" | "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" | "Enter" | " ") { return Ok(false); }
    let Some(domain) = world.domain_id.as_deref().filter(|s| !s.is_empty()) else { return Ok(false); };
    CURSORS.with(|c| {
        let mut cursors = c.borrow_mut();
        if !cursors.contains_key(&scene.host_id) && cursors.len() >= 256 { return Ok(false); }
        let cursor = cursors.entry(scene.host_id.clone()).or_default();
        if cursor.source != world.instances_json { cursor.items = items(&world.instances_json); cursor.source.clone_from(&world.instances_json); }
        if cursor.items.is_empty() { return Ok(false); }
        cursor.index = cursor.index.min(cursor.items.len() - 1);
        if let Some(next) = move_index(cursor.index, cursor.items.len(), key) { cursor.index = next; cursor.active = true; return Ok(true); }
        let item = &cursor.items[cursor.index];
        let granularity = item.granularity.as_deref().filter(|s| !s.is_empty()).or(world.domain_granularity_id.as_deref().filter(|s| !s.is_empty())).unwrap_or("handle");
        let targets = json!([{ "granularity": granularity, "id": item.target }]).to_string();
        let merge = merge_mode(selection.get("selectionMergeMode").and_then(Value::as_str), shift, ctrl);
        let bytes = semio_ui_action::checked_action_string_bytes(&[&scene.controller_id, "interactionSelect", "domainId", domain, "targets", &targets, "merge", merge, "method", "pick"])?;
        let mut batch = input.reserve_actions(1, bytes)?;
        batch.action(&scene.controller_id, "interactionSelect", bytes, |builder| { builder.begin_object(None)?; builder.string(Some("domainId"), domain)?; builder.string(Some("targets"), &targets)?; builder.string(Some("merge"), merge)?; builder.string(Some("method"), "pick")?; builder.end_container() })?;
        batch.publish()?; cursor.active = true; Ok(true)
    })
}
