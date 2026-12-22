//! 🪟️ The headless view session as data: the default view of an app, host-owned view changes and verb paging, JSON in and JSON out.

use serde_json::{Value, json};

fn rows<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value[key].as_array().map(Vec::as_slice).unwrap_or_default()
}

fn find<'a>(value: &'a Value, key: &str, id: &str) -> Option<&'a Value> {
    rows(value, key).iter().find(|row| row["id"] == id)
}

fn focus(app: &Value, view: &mut Value, window: &str) -> Result<(), String> {
    let kind = rows(view, "windowInstances").iter().find(|row| row["id"] == window).map(|row| row["windowKindId"].clone()).ok_or_else(|| format!("no window `{window}` is open in this view session"))?;
    for key in ["windowId", "focusedWindowId"] {
        view[key] = json!(window);
    }
    view["activeWindowKindId"] = kind.clone();
    let utility = match view["activeUtilityByWindowId"].get(window) {
        Some(utility) => utility.clone(),
        None => kind.as_str().and_then(|kind| find(app, "windowKinds", kind)).map(|kind| kind["initialUtilityId"].clone()).unwrap_or(Value::Null),
    };
    set_or_remove(view, "activeUtilityId", utility);
    Ok(())
}

fn set_or_remove(view: &mut Value, key: &str, value: Value) {
    let Some(object) = view.as_object_mut() else { return };
    if value.is_null() {
        object.remove(key);
    } else {
        object.insert(key.to_string(), value);
    }
}

/// 🌱️ The view a shell would open first: the default mode, one window per window kind, the first one focused with its initial utility.
pub fn default_view(app: &Value, locale: &str, terminology: &str) -> Value {
    let windows: Vec<Value> = rows(app, "windowKinds").iter().map(|kind| json!({ "id": kind["id"], "windowKindId": kind["id"] })).collect();
    let utilities: serde_json::Map<String, Value> = rows(app, "windowKinds").iter().filter_map(|kind| Some((kind["id"].as_str()?.to_string(), kind.get("initialUtilityId").filter(|utility| !utility.is_null())?.clone()))).collect();
    let mut view = json!({ "activeModeId": app["defaultModeId"], "locale": locale, "terminology": terminology, "windowInstances": windows, "activeUtilityByWindowId": utilities });
    if let Some(first) = rows(app, "windowKinds").first().and_then(|kind| kind["id"].as_str()) {
        let first = first.to_string();
        let _ = focus(app, &mut view, &first);
    }
    view
}

/// 🎚️ Applies `mode`, `window`, `tool` and `utility` in that order against what the app declares; names what changed or refuses without changing anything.
pub fn apply_view_change(app: &Value, view: &Value, change: &Value) -> Result<(Value, Vec<&'static str>), String> {
    let mut next = view.clone();
    let mut changed = Vec::new();
    if let Some(mode) = change.get("mode").and_then(Value::as_str) {
        find(app, "modes", mode).ok_or_else(|| format!("the app declares no mode `{mode}`"))?;
        next["activeModeId"] = json!(mode);
        set_or_remove(&mut next, "activeToolId", Value::Null);
        changed.push("mode");
    }
    if let Some(window) = change.get("window").and_then(Value::as_str) {
        focus(app, &mut next, window)?;
        changed.push("window");
    }
    if let Some(tool) = change.get("tool") {
        if let Some(tool) = tool.as_str() {
            let mode = next["activeModeId"].as_str().and_then(|mode| find(app, "modes", mode));
            if !mode.is_some_and(|mode| rows(mode, "tools").iter().any(|candidate| candidate == tool)) {
                return Err(format!("the active mode offers no tool `{tool}`"));
            }
        }
        set_or_remove(&mut next, "activeToolId", tool.clone());
        changed.push("tool");
    }
    if let Some(utility) = change.get("utility") {
        let window = next["windowId"].as_str().ok_or("this view session has no focused window")?.to_string();
        if let Some(utility) = utility.as_str() {
            let kind = next["activeWindowKindId"].as_str().and_then(|kind| find(app, "windowKinds", kind));
            if !kind.is_some_and(|kind| rows(kind, "utilities").iter().any(|candidate| candidate == utility)) {
                return Err(format!("window `{window}` offers no utility `{utility}`"));
            }
        }
        next["activeUtilityByWindowId"][window.as_str()] = utility.clone();
        set_or_remove(&mut next, "activeUtilityId", utility.clone());
        changed.push("utility");
    }
    Ok((next, changed))
}

/// 📃️ One page of verbs whose id or title contains `query`, with the total and the cursor of the rest.
pub fn page_verbs(verbs: &[Value], query: Option<&str>, cursor: Option<&str>, limit: usize) -> Value {
    let needle = query.map(str::to_lowercase);
    let matching: Vec<&Value> = verbs.iter().filter(|verb| needle.as_deref().is_none_or(|needle| ["verbId", "title"].iter().any(|key| verb[*key].as_str().is_some_and(|text| text.to_lowercase().contains(needle))))).collect();
    let start = cursor.and_then(|cursor| cursor.parse::<usize>().ok()).unwrap_or(0).min(matching.len());
    let end = start.saturating_add(limit).min(matching.len());
    json!({ "items": matching[start..end], "total": matching.len(), "nextCursor": (end < matching.len()).then(|| end.to_string()) })
}
