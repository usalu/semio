//! 📨️ Target-neutral operation publication decoding.

/// 🏁️ One guest publication that answered no host call, as the browser bridge queued it (`WgpuOperationPublication`,
/// `🎯️targets/🧊️wgpu/🐚️plugin-bridge/🟦️.ts`): a typed operation's completion (`completed`) or a UI-progress frame, with
/// the dirty scope and the history patch it carried. `fault` is the standing drain's own failure; `resync` says entries
/// were lost before this one, so the whole history projection has to be read again. What each one owes the shell is the
/// shared corpus `🛠️ShellHelpers/🧫️fixtures/🧫️operation-publication/🔣️.json`.
#[derive(Debug)]
pub struct OperationPublication {
    pub completed: bool,
    pub operation: Option<u64>,
    pub ui_scope: semio_framework::kernel::UiDirtyScope,
    pub history_patch: Option<semio_framework::kernel::HistoryPatch>,
    pub fault: Option<String>,
    pub resync: bool,
}

/// 🧯️ What an unreadable bridge answer becomes: a fault the shell tells, and a re-read of everything it may have hidden.
fn unreadable_operation_publication(detail: String) -> OperationPublication {
    OperationPublication { completed: false, operation: None, ui_scope: semio_framework::kernel::UiDirtyScope::Full, history_patch: None, fault: Some(format!("wgpu-bridge.operation-publication.unreadable: {detail}")), resync: true }
}

/// 🏁️ Reads the bridge's publication array (`takeOperationPublications`). An array or an entry this host cannot read is
/// answered as a fault publication naming what was unreadable — nothing a guest published is dropped in silence.
pub fn operation_publications_from_json(text: &str) -> Vec<OperationPublication> {
    match serde_json::from_str::<serde_json::Value>(text) {
        Ok(serde_json::Value::Array(entries)) => entries.iter().map(|entry| operation_publication_from_json(entry).unwrap_or_else(unreadable_operation_publication)).collect(),
        Ok(_) => vec![unreadable_operation_publication("expected an array".to_string())],
        Err(error) => vec![unreadable_operation_publication(error.to_string())],
    }
}

/// 🏁️ One entry of [`operation_publications_from_json`]: an absent or null scope asks for nothing, an absent patch is none.
fn operation_publication_from_json(entry: &serde_json::Value) -> Result<OperationPublication, String> {
    let member = |name: &str| entry.get(name).filter(|value| !value.is_null());
    let ui_scope = match member("uiScope") {
        Some(scope) => semio_framework_pack_json::from_json_str::<semio_framework::kernel::UiDirtyScope>(&scope.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| format!("uiScope: {error}"))?,
        None => semio_framework::kernel::UiDirtyScope::None,
    };
    let history_patch = match member("historyPatch") {
        Some(patch) => Some(semio_framework_pack_json::from_json_str::<semio_framework::kernel::HistoryPatch>(&patch.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| format!("historyPatch: {error}"))?),
        None => None,
    };
    Ok(OperationPublication {
        completed: member("completed").and_then(serde_json::Value::as_bool).unwrap_or(false),
        operation: member("operation").and_then(serde_json::Value::as_str).and_then(|operation| operation.parse().ok()),
        ui_scope,
        history_patch,
        fault: member("fault").and_then(serde_json::Value::as_str).map(str::to_string),
        resync: member("resync").and_then(serde_json::Value::as_bool).unwrap_or(false),
    })
}

