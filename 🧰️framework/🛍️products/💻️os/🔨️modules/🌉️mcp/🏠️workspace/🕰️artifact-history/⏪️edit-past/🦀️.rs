//! ⏪️ `history_apply` `editPast`: changes the inputs of one past operation in one call, by driving the editor's own history
//! edit verbs (`begin → input → accept → finalize → commit`) and reading the `sessions` state part between them. The result
//! is always kept as a new alternative, so nothing recorded is overwritten; overwriting stays with `historyEditCommit` and
//! its approval. Any refusal leaves the session closed and the document unchanged.

use super::typed_reason;
use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use serde_json::{Value, json};

/// 🚚️ The guest the drive runs against: one history edit verb, and what is open afterwards.
pub(crate) trait PastEditGuest {
    fn verb(&mut self, verb: &str, input: Value) -> Result<(), GatewayError>;
    /// 🛋️ The `historyEdit` of the `sessions` state part, `null` when no session is open.
    fn session(&mut self) -> Result<Value, GatewayError>;
}

/// 📋️ What one call asks: the operation, its new inputs (`{path, value}`) and the name of the alternative that keeps them.
pub(crate) struct PastEdit<'call> {
    pub mutation_id: &'call str,
    pub inputs: &'call [Value],
    pub name: &'call str,
}

fn refused(code: &str, en: &str, de: &str, session: &Value) -> Value {
    let mut reason = typed_reason(code, en, de);
    reason["session"] = session.clone();
    reason
}

fn steps(guest: &mut impl PastEditGuest, edit: &PastEdit<'_>) -> Result<Option<Value>, GatewayError> {
    for input in edit.inputs {
        guest.verb("historyEditInput", json!({ "path": input["path"], "value": input["value"] }))?;
        let session = guest.session()?;
        if !session["draft"]["refused"].is_null() {
            return Ok(Some(refused("input-refused", "The operation refuses this input.", "Die Operation lehnt diese Eingabe ab.", &session)));
        }
    }
    guest.verb("historyEditAccept", json!({}))?;
    let session = guest.session()?;
    if session["canFinalize"] != true {
        return Ok(Some(refused("replay-blocked", "With these inputs the later operations cannot be replayed; `session` names the problems.", "Mit diesen Eingaben lassen sich die späteren Operationen nicht wiederholen; `session` nennt die Probleme.", &session)));
    }
    guest.verb("historyEditFinalize", json!({}))?;
    guest.verb("historyEditCommit", json!({ "name": edit.name }))?;
    let session = guest.session()?;
    if !session.is_null() {
        return Ok(Some(refused("not-committed", "The edit was not committed; `session` says where it stopped.", "Die Änderung wurde nicht übernommen; `session` sagt, wo sie stehen blieb.", &session)));
    }
    Ok(None)
}

/// ▶️ Runs the edit; `Some(reason)` when the editor refused it. A session someone has open is never taken over.
pub(crate) fn drive(guest: &mut impl PastEditGuest, edit: &PastEdit<'_>) -> Result<Option<Value>, GatewayError> {
    let open = guest.session()?;
    if !open.is_null() {
        return Ok(Some(refused("session-open", "A history edit is already open on this document; finish or exit it first.", "Auf diesem Dokument ist bereits eine Verlaufsbearbeitung offen; zuerst abschliessen oder verlassen.", &open)));
    }
    guest.verb("historyEditBegin", json!({ "mutationId": edit.mutation_id }))?;
    if guest.session()?.is_null() {
        return Ok(Some(typed_reason("not-editable", "This operation cannot be edited.", "Diese Operation lässt sich nicht bearbeiten.")));
    }
    let done = steps(guest, edit);
    if !matches!(done, Ok(None)) {
        let exited = guest.verb("historyEditExit", json!({}));
        if done.is_ok() {
            exited?;
        }
    }
    done
}

/// 🔎️ The mutation `history_get` lists at `op_index` of the entry that wrote `edit_id`.
pub(crate) fn mutation_of<'entries>(entries: &'entries [Value], edit_id: &str, op_index: u64) -> Result<&'entries str, GatewayError> {
    entries
        .iter()
        .find(|entry| entry["editId"] == edit_id)
        .and_then(|entry| entry["mutations"].as_array()?.iter().find(|mutation| mutation["opIndex"] == op_index)?["mutationId"].as_str())
        .ok_or_else(|| GatewayError::new(GatewayErrorCode::NotFound, format!("no operation {op_index} in history edit `{edit_id}`; history_get lists each entry's operations")))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
