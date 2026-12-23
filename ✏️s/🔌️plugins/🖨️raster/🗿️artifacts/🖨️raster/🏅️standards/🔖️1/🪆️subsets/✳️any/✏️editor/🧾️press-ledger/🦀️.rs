//! 🧾️ Which presses of this person's paint commands a published layer render contains. A press is the ephemeral id a host
//! gives one paint command; it lives here, never in an edit. The ledger notes the history transaction a press became, or
//! its refusal, per app instance, window and layer; a render reads each transaction's state from the history of the very
//! document it paints. A press whose operation ended without publishing is `failed` once, so its host sends it again,
//! and `refused` when that fails too. The `session` published beside `presses` is new on every guest start: a host that
//! sees it change knows the ledger was lost.
//!
//! @see 🧬️schema/🔣️.json the published `presses` member of `documentSyncJson`

use semio_framework_pack_json::Value;
use std::cell::RefCell;
use std::sync::OnceLock;
use std::collections::hash_map::RandomState;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::hash::BuildHasher;

/// 🧮️ Presses remembered per window and layer; older ones count as contained.
pub const PRESSES_PER_LAYER: usize = 256;
/// 📏️ The longest press id that is remembered.
pub const PRESS_ID_MAXIMUM_BYTES: usize = 64;
/// 🗂️ Layers remembered per window, the least recently painted forgotten first.
const LAYERS_PER_WINDOW: usize = 64;
/// 🪟️ Windows remembered, the least recently painted in forgotten first.
const WINDOWS: usize = 32;
/// 🔂️ How often a press is run before its failure counts as a refusal.
const ATTEMPTS: u8 = 2;
/// 🕳️ Stands for the operation of a command that failed before it was admitted; it has ended.
const UNADMITTED: u64 = u64::MAX;
/// 🖌️ One press: the transaction it became and the operation that carries it; neither when it was refused.
struct Press {
    id: String,
    edit: Option<String>,
    operation: Option<u64>,
    attempts: u8,
}

/// 🥞️ The presses on one layer in the order they were first noted.
struct Layer {
    id: String,
    presses: VecDeque<Press>,
    forgot: bool,
}

/// 🪟️ One window of one app instance and the layers painted from it.
struct Window {
    instance: u32,
    id: String,
    layers: VecDeque<Layer>,
}

/// 🖌️ What one pixel command names: its press and layer and, of `paintStroke` only, the stroke open in its window as
/// `(press, layer)` and its `phase`.
#[derive(Clone, Copy, Default)]
pub struct PressDispatch<'a> {
    pub press: Option<&'a str>,
    pub layer: &'a str,
    pub open: Option<(&'a str, &'a str)>,
    pub phase: Option<&'a str>,
}

/// 📒️ The presses of every window.
#[derive(Default)]
pub struct PressLedger {
    windows: VecDeque<Window>,
}

/// ⬆️ Moves the item `is` names to the back, adding `new` when none does, and keeps the last `capacity`.
fn recent<T>(items: &mut VecDeque<T>, is: impl Fn(&T) -> bool, new: impl FnOnce() -> T, capacity: usize) -> Option<&mut T> {
    let item = items.iter().position(is).and_then(|at| items.remove(at)).unwrap_or_else(new);
    items.push_back(item);
    while items.len() > capacity {
        items.pop_front();
    }
    items.back_mut()
}

impl Layer {
    fn trim(&mut self) {
        while self.presses.len() > PRESSES_PER_LAYER {
            self.presses.pop_front();
            self.forgot = true;
        }
    }
}

impl PressLedger {
    fn layer(&mut self, instance: u32, window: &str, layer: &str, press: &str) -> Option<&mut Layer> {
        if press.is_empty() || press.len() > PRESS_ID_MAXIMUM_BYTES || layer.is_empty() {
            return None;
        }
        let window = recent(&mut self.windows, |held| held.instance == instance && held.id == window, || Window { instance, id: window.to_owned(), layers: VecDeque::new() }, WINDOWS)?;
        recent(&mut window.layers, |held| held.id == layer, || Layer { id: layer.to_owned(), presses: VecDeque::new(), forgot: false }, LAYERS_PER_WINDOW)
    }

    /// 🎫️ Notes that the command deciding `press` was admitted as `operation`, or with `None` that it failed before it got
    /// one; `true` when that changed what the press stands for. A press under way or already decided keeps its run.
    pub fn admit(&mut self, instance: u32, window: &str, layer: &str, press: &str, operation: Option<u64>, ended: impl Fn(u64) -> bool) -> bool {
        let Some(layer) = self.layer(instance, window, layer, press) else { return false };
        let admitted = Some(operation.unwrap_or(UNADMITTED));
        match layer.presses.iter_mut().find(|held| held.id == press) {
            Some(held) => {
                if !held.operation.is_some_and(|earlier| earlier == UNADMITTED || ended(earlier)) {
                    return false;
                }
                held.operation = admitted;
                held.attempts = held.attempts.saturating_add(1);
            }
            None => layer.presses.push_back(Press { id: press.to_owned(), edit: None, operation: admitted, attempts: 1 }),
        }
        layer.trim();
        true
    }

    /// 🚦️ Notes that `operation` is about to run `press`; `false` when the press must not run again, because an earlier
    /// run of it is still under way or its pixels reached the history (`listed`).
    pub fn begin(&mut self, instance: u32, window: &str, layer: &str, press: &str, operation: u64, ended: impl Fn(u64) -> bool, listed: impl Fn(&str) -> bool) -> bool {
        let Some(layer) = self.layer(instance, window, layer, press) else { return true };
        match layer.presses.iter_mut().find(|held| held.id == press) {
            Some(held) => {
                let admitted = held.operation == Some(operation);
                if held.edit.as_deref().is_some_and(listed) || !admitted && held.operation.map_or(held.edit.is_some(), |earlier| earlier != UNADMITTED && !ended(earlier)) {
                    return false;
                }
                held.edit = None;
                held.operation = Some(operation);
                held.attempts = held.attempts.saturating_add(u8::from(!admitted));
            }
            None => layer.presses.push_back(Press { id: press.to_owned(), edit: None, operation: Some(operation), attempts: 1 }),
        }
        layer.trim();
        true
    }

    /// 🖊️ Notes that `press` on `layer` became the transaction `edit`, or with `None` that it was refused. A refusal never
    /// replaces a transaction: a late tick or abort of a committed press changes nothing.
    pub fn record(&mut self, instance: u32, window: &str, layer: &str, press: &str, edit: Option<&str>) {
        let Some(layer) = self.layer(instance, window, layer, press) else { return };
        match layer.presses.iter_mut().find(|held| held.id == press) {
            Some(held) => match edit {
                Some(edit) => held.edit = Some(edit.to_owned()),
                None if held.edit.is_none() => held.operation = None,
                None => {}
            },
            None => layer.presses.push_back(Press { id: press.to_owned(), edit: edit.map(str::to_owned), operation: None, attempts: 1 }),
        }
        layer.trim();
    }

    /// 🏁️ Records what one command did: `Err` when it was refused, else the transaction it committed, if
    /// any. A stream tick decides nothing about its own press; an abort refuses it; a dispatch of another press ends the
    /// open stroke, which is then refused.
    pub fn settle(&mut self, instance: u32, window: &str, dispatch: PressDispatch<'_>, outcome: Result<Option<&str>, ()>) {
        let aborts = dispatch.phase == Some("abort");
        let press = dispatch.press.filter(|press| !press.is_empty()).or_else(|| dispatch.open.filter(|_| aborts).map(|(press, _)| press));
        if let Some((open, layer)) = dispatch.open.filter(|(open, _)| outcome.is_ok() && !aborts && dispatch.phase != Some("refresh") && press != Some(*open)) {
            self.record(instance, window, layer, open, None);
        }
        let Some(press) = press else { return };
        let layer = if dispatch.layer.is_empty() { dispatch.open.map_or("", |(_, layer)| layer) } else { dispatch.layer };
        match outcome {
            Ok(_) if dispatch.phase == Some("stream") => {}
            Ok(edit) if !aborts => self.record(instance, window, layer, press, edit),
            _ => self.record(instance, window, layer, press, None),
        }
    }

    /// 📤️ The `presses` value of one window's render: per layer the presses `applied`, `refused`, `withdrawn` and, when
    /// there are any, `failed`, and `oldest`, the oldest press still named, once older ones were forgotten. `edits` is the history of the painted
    /// document as `(transaction, whether its pixels are in the document)`; a press whose transaction it does not list
    /// yet is named nowhere. `None` when there is nothing to say.
    pub fn publication<'a>(&self, instance: u32, window: &str, edits: impl IntoIterator<Item = (&'a str, bool)>, ended: impl Fn(u64) -> bool) -> Option<String> {
        let window = self.windows.iter().find(|held| held.instance == instance && held.id == window)?;
        let wanted: BTreeSet<&str> = window.layers.iter().flat_map(|layer| layer.presses.iter()).filter_map(|press| press.edit.as_deref()).collect();
        let shown: BTreeMap<&str, bool> = edits.into_iter().filter(|(edit, _)| wanted.contains(edit)).collect();
        let quoted = |text: &str| semio_framework_pack_json::to_string(&Value::String(text.to_owned()));
        let list = |ids: &[String]| format!("[{}]", ids.join(","));
        let layers: BTreeMap<&str, String> = window.layers.iter().filter_map(|layer| {
            let (mut applied, mut refused, mut withdrawn, mut failed) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
            for press in &layer.presses {
                match (press.edit.as_deref().and_then(|edit| shown.get(edit)), press.operation) {
                    (Some(true), _) => applied.push(quoted(&press.id)),
                    (Some(false), _) => withdrawn.push(quoted(&press.id)),
                    (None, Some(operation)) if operation == UNADMITTED || ended(operation) => if press.attempts < ATTEMPTS { failed.push(quoted(&press.id)) } else { refused.push(quoted(&press.id)) },
                    (None, None) if press.edit.is_none() => refused.push(quoted(&press.id)),
                    (None, _) => {}
                }
            }
            let oldest = layer.presses.front().filter(|_| layer.forgot).map(|press| format!(",\"oldest\":{}", quoted(&press.id)));
            if oldest.is_none() && applied.is_empty() && refused.is_empty() && withdrawn.is_empty() && failed.is_empty() {
                return None;
            }
            let failed = Some(&failed).filter(|failed| !failed.is_empty()).map(|failed| format!(",\"failed\":{}", list(failed)));
            Some((layer.id.as_str(), format!("{{\"applied\":{},\"refused\":{},\"withdrawn\":{}{}{}}}", list(&applied), list(&refused), list(&withdrawn), failed.unwrap_or_default(), oldest.unwrap_or_default())))
        }).collect();
        if layers.is_empty() {
            return None;
        }
        Some(format!("{{{}}}", layers.into_iter().map(|(layer, presses)| format!("{}:{presses}", quoted(layer))).collect::<Vec<_>>().join(",")))
    }
}

thread_local! {
    static PRESSES: RefCell<PressLedger> = RefCell::new(PressLedger::default());
}

/// 🪪️ The identity of this guest session, new on every start: sixteen hex digits.
pub fn session_identity() -> &'static str {
    static SESSION: OnceLock<String> = OnceLock::new();
    SESSION.get_or_init(|| format!("{:016x}", RandomState::new().hash_one(PRESSES_PER_LAYER)))
}

/// 📒️ Runs `use_ledger` on this session's ledger.
pub fn with_presses<R>(use_ledger: impl FnOnce(&mut PressLedger) -> R) -> R {
    PRESSES.with_borrow_mut(use_ledger)
}

/// 🕰️ Every history row's transaction with whether its pixels are in the document: applied and not wholly withdrawn.
fn shown_edits(history: &semio_plugin::HistoryView) -> impl Iterator<Item = (&str, bool)> {
    history.commands.iter().filter_map(|row| row.transaction.as_ref().map(|transaction| (transaction.id.as_str(), row.applied && (row.mutations.is_empty() || row.mutations.iter().any(|mutation| !mutation.withdrawn)))))
}

/// 📮️ Adds the `session` identity and the window's `presses` member to the `documentSyncJson` of a render of the document `history` belongs to. It
/// is there from the first render on, empty while there is nothing to say, so a host knows that presses will be listed
/// before the first one is.
pub fn publish_presses(document_sync_json: &mut String, instance: u32, window: &str, history: &semio_plugin::HistoryView) {
    let ended = |operation| semio_plugin::operation_ended_unpublished(instance, operation);
    let presses = with_presses(|ledger| ledger.publication(instance, window, shown_edits(history), ended)).unwrap_or_else(|| "{}".into());
    if document_sync_json.ends_with('}') {
        document_sync_json.pop();
        document_sync_json.push_str(",\"session\":\"");
        document_sync_json.push_str(session_identity());
        document_sync_json.push_str("\",\"presses\":");
        document_sync_json.push_str(&presses);
        document_sync_json.push('}');
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
