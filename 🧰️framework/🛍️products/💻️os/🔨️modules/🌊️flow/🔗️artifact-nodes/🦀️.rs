//! 🔗️ Flow artifact nodes: evaluation only states intents; this crate decides, purely, which of them still have to be sent.
//!
//! Schema: `🧬️schema/🔣️.json`. Shared cases: `🧪️tests/🧫️fixtures/🔣️.json`.

use semio_framework_value::{DslValue, Number};
use semio_framework_value_derive::{FromValue, ToValue};
use std::collections::{BTreeMap, BTreeSet};

#[path = "🚪️outputs/🦀️.rs"]
pub mod outputs;
#[path = "🔌️ports/🦀️.rs"]
pub mod ports;
#[path = "♻️cycles/🦀️.rs"]
pub mod cycles;
#[path = "🧮️operators/🦀️.rs"]
pub mod operators;
#[path = "🔁️host/🦀️.rs"]
pub mod host;
#[path = "🫧️ephemeral/🦀️.rs"]
pub mod ephemeral;
#[path = "🎛️controls/🦀️.rs"]
pub mod controls;

/// 🧮️ Canonical text of a value: keys sorted by their bytes, whole numbers as digits, other numbers as `~` and their IEEE-754 bits.
pub fn canonical(value: &DslValue) -> String {
    let mut out = String::new();
    write_value(value, &mut out, &|number, out| {
        let float = number.as_f64();
        if float.fract() == 0.0 && float.abs() <= 9_007_199_254_740_991.0 {
            out.push_str(&(float as i64).to_string());
        } else {
            out.push_str(&format!("~{:016x}", float.to_bits()));
        }
    });
    out
}

/// ✍️ Compact JSON with sorted keys and the caller's number spelling.
pub(crate) fn write_value(value: &DslValue, out: &mut String, number: &dyn Fn(&Number, &mut String)) {
    match value {
        DslValue::Null => out.push_str("null"),
        DslValue::Bool(flag) => out.push_str(if *flag { "true" } else { "false" }),
        DslValue::Number(inner) => number(inner, out),
        DslValue::String(text) => write_text(text, out),
        DslValue::Bytes(bytes) => write_text(&semio_framework_hash::hex_lower(bytes), out),
        DslValue::Array(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_value(item, out, number);
            }
            out.push(']');
        }
        DslValue::Object(entries) => {
            let sorted: BTreeMap<&str, &DslValue> = entries.iter().map(|(key, item)| (key.as_str(), item)).collect();
            out.push('{');
            for (index, (key, item)) in sorted.into_iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_text(key, out);
                out.push(':');
                write_value(item, out, number);
            }
            out.push('}');
        }
    }
}

fn write_text(text: &str, out: &mut String) {
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            control if control < ' ' => out.push_str(&format!("\\u{:04x}", control as u32)),
            other => out.push(other),
        }
    }
    out.push('"');
}

/// 🪪️ First 32 hex digits of the SHA-256 of a value's canonical text.
pub fn digest(value: &DslValue) -> String {
    let mut hex = semio_framework_hash::sha256_hex(canonical(value).as_bytes());
    hex.truncate(32);
    hex
}

fn text(value: &str) -> DslValue {
    DslValue::String(value.to_string())
}

fn number(value: u64) -> DslValue {
    DslValue::Number(Number::UInt(value))
}

fn optional(value: Option<&str>) -> DslValue {
    value.map_or(DslValue::Null, text)
}

fn item_value(item: &[u32]) -> DslValue {
    DslValue::Array(item.iter().map(|index| number(u64::from(*index))).collect())
}

/// 🔖️ Whether a reference follows its source or stays at one checkpoint.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub enum Pin {
    Live,
    Checkpoint(String),
}

/// 🧷️ An artifact reference as it travels on wires and in lists.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct Reference {
    #[value(rename = "$schema")]
    pub schema: String,
    pub space_id: String,
    pub artifact_id: String,
    pub kind: String,
    pub pin: Pin,
}

/// 🎬️ What a node wants done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub enum Op {
    Create,
    Update,
}

/// ⏲️ When an intent leaves: on the node's button, or by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub enum Apply {
    Manual,
    Live,
}

/// 🎯️ One evaluated create or update node (one per list item).
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct Intent {
    pub node: String,
    pub item: Vec<u32>,
    pub op: Op,
    pub apply: Apply,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<Reference>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub mutation: Option<String>,
    pub inputs: DslValue,
}

/// 🚫️ A refusal that holds for every collaborator and is therefore recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "kebab-case")]
pub enum SharedFailure {
    Conflict,
    TargetDeleted,
    Invalid,
}

/// 🙅️ A refusal that concerns only the acting person or their connection and is never recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "kebab-case")]
pub enum LocalFailure {
    MissingRight,
    Unavailable,
}

/// 📜️ The events of the "last applied" state, stored in the Flow document.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(tag = "event", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Event {
    Sent { node: String, item: Vec<u32>, mutation_id: String, input_hash: String, op: Op },
    Applied { node: String, item: Vec<u32>, mutation_id: String, artifact_id: String, revision: String, #[value(default, skip_serializing_if = "Option::is_none")] duplicate: Option<bool> },
    Failed { node: String, item: Vec<u32>, mutation_id: String, code: SharedFailure },
    Released { node: String, item: Vec<u32> },
}

impl Event {
    fn slot(&self) -> SlotKey {
        match self {
            Self::Sent { node, item, .. } | Self::Applied { node, item, .. } | Self::Failed { node, item, .. } | Self::Released { node, item } => (node.clone(), item.clone()),
        }
    }
}

/// 🗝️ A node and one item path of it.
pub type SlotKey = (String, Vec<u32>);

/// 📤️ A mutation that was recorded as sent and has no answer yet.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct Pending {
    pub mutation_id: String,
    pub input_hash: String,
    pub creating: bool,
}

/// 🧱️ The recorded refusal of one mutation.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct Failure {
    pub mutation_id: String,
    pub input_hash: String,
    pub code: SharedFailure,
}

/// 🗃️ What is known about one slot.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct Slot {
    #[value(default)]
    pub sequence: u64,
    #[value(default)]
    pub generation: u64,
    #[value(default)]
    pub artifact_id: Option<String>,
    #[value(default)]
    pub owned: bool,
    #[value(default)]
    pub revision: Option<String>,
    #[value(default)]
    pub applied_hash: Option<String>,
    #[value(default)]
    pub applied_id: Option<String>,
    #[value(default)]
    pub last_id: Option<String>,
    #[value(default)]
    pub pending: Option<Pending>,
    #[value(default)]
    pub failed: Option<Failure>,
}

/// 🧾️ The fold of the recorded events.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Applied {
    pub slots: BTreeMap<SlotKey, Slot>,
}

impl Applied {
    /// 🪢️ Folds events in their log order; duplicates from collaborators change nothing.
    pub fn fold<'a>(events: impl IntoIterator<Item = &'a Event>) -> Self {
        let mut applied = Self::default();
        for event in events {
            applied.apply(event);
        }
        applied
    }

    /// ➕️ Folds one event.
    pub fn apply(&mut self, event: &Event) {
        let slot = self.slots.entry(event.slot()).or_default();
        match event {
            Event::Sent { mutation_id, input_hash, op, .. } => {
                if slot.applied_id.as_ref() == Some(mutation_id) {
                    return;
                }
                if slot.last_id.as_ref() != Some(mutation_id) {
                    slot.sequence += 1;
                }
                slot.last_id = Some(mutation_id.clone());
                slot.pending = Some(Pending { mutation_id: mutation_id.clone(), input_hash: input_hash.clone(), creating: *op == Op::Create && slot.artifact_id.is_none() });
                slot.failed = None;
            }
            Event::Applied { mutation_id, artifact_id, revision, duplicate, .. } => match slot.pending.take() {
                Some(pending) if pending.mutation_id == *mutation_id => {
                    slot.applied_hash = (!(pending.creating && *duplicate == Some(true))).then_some(pending.input_hash);
                    slot.applied_id = Some(mutation_id.clone());
                    slot.artifact_id = Some(artifact_id.clone());
                    slot.revision = Some(revision.clone());
                    slot.owned |= pending.creating;
                    slot.failed = None;
                }
                other => {
                    slot.pending = other;
                    slot.artifact_id.get_or_insert_with(|| artifact_id.clone());
                }
            },
            Event::Failed { mutation_id, code, .. } => match slot.pending.take() {
                Some(pending) if pending.mutation_id == *mutation_id => slot.failed = Some(Failure { mutation_id: pending.mutation_id, input_hash: pending.input_hash, code: *code }),
                other => slot.pending = other,
            },
            Event::Released { .. } => *slot = Slot { sequence: slot.sequence, generation: slot.generation + 1, ..Slot::default() },
        }
    }
}

/// 🧭️ Ephemeral knowledge of this device: what is under way, what was refused to this person, which buttons were pressed, which nodes have no result.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct Context {
    #[value(default)]
    pub in_flight: Vec<String>,
    #[value(default)]
    pub refused: BTreeMap<String, LocalFailure>,
    #[value(default)]
    pub run: Vec<String>,
    #[value(default)]
    pub suspended: Vec<String>,
}

/// 📮️ One mutation to hand to the host; all sends of one run form one transaction.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct Outgoing {
    pub node: String,
    pub item: Vec<u32>,
    pub op: Op,
    pub mutation_id: String,
    pub inputs: DslValue,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub space_id: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub artifact_id: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub mutation: Option<String>,
}

/// ⏸️ Why a changed intent does not leave yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "kebab-case")]
pub enum HoldReason {
    InFlight,
    Manual,
}

/// ✋️ A slot that waits.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
pub struct Hold {
    pub node: String,
    pub item: Vec<u32>,
    pub reason: HoldReason,
}

/// 🚨️ A slot that shows an error.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
pub struct NodeError {
    pub node: String,
    pub item: Vec<u32>,
    pub code: String,
}

/// 🍂️ An artifact whose item vanished; only an explicit `released` event gives it up.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct Orphan {
    pub node: String,
    pub item: Vec<u32>,
    pub artifact_id: String,
}

/// 🧺️ The answer of one reconcile run: `events` are recorded before `sends` leave.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
pub struct Outcome {
    pub sends: Vec<Outgoing>,
    pub events: Vec<Event>,
    pub holds: Vec<Hold>,
    pub errors: Vec<NodeError>,
    pub orphans: Vec<Orphan>,
}

/// 📩️ The host's answer for one send of a transaction.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct Answer {
    pub mutation_id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub artifact_id: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub duplicate: Option<bool>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// 🧷️ What answers change: events for the document, and refusals this device keeps to itself.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
pub struct Settlement {
    pub events: Vec<Event>,
    pub refused: BTreeMap<String, LocalFailure>,
}

/// 📬️ Turns answers into events; a send without an answer stays pending and leaves again with the same id.
pub fn settle(sends: &[Outgoing], answers: &[Answer]) -> Settlement {
    let mut settlement = Settlement::default();
    for answer in answers {
        let Some(send) = sends.iter().find(|send| send.mutation_id == answer.mutation_id) else { continue };
        let (node, item, mutation_id) = (send.node.clone(), send.item.clone(), send.mutation_id.clone());
        let code = match answer.code.as_deref() {
            None => {
                if let (Some(artifact_id), Some(revision)) = (answer.artifact_id.clone(), answer.revision.clone()) {
                    settlement.events.push(Event::Applied { node, item, mutation_id, artifact_id, revision, duplicate: answer.duplicate });
                }
                continue;
            }
            Some("missing-right") => {
                settlement.refused.insert(mutation_id, LocalFailure::MissingRight);
                continue;
            }
            Some("unavailable" | "capability") => {
                settlement.refused.insert(mutation_id, LocalFailure::Unavailable);
                continue;
            }
            Some("conflict") => SharedFailure::Conflict,
            Some("target-deleted") => SharedFailure::TargetDeleted,
            Some(_) => SharedFailure::Invalid,
        };
        settlement.events.push(Event::Failed { node, item, mutation_id, code });
    }
    settlement
}

fn local_code(failure: LocalFailure) -> &'static str {
    match failure {
        LocalFailure::MissingRight => "missing-right",
        LocalFailure::Unavailable => "unavailable",
    }
}

fn shared_code(failure: SharedFailure) -> &'static str {
    match failure {
        SharedFailure::Conflict => "conflict",
        SharedFailure::TargetDeleted => "target-deleted",
        SharedFailure::Invalid => "invalid",
    }
}

/// 🫆️ Hash of everything that makes a mutation different.
pub fn input_hash(intent: &Intent) -> String {
    digest(&DslValue::object([
        ("op".to_string(), intent.op.to_value_text()),
        ("kind".to_string(), optional(intent.kind.as_deref())),
        ("name".to_string(), optional(intent.name.as_deref())),
        ("mutation".to_string(), optional(intent.mutation.as_deref())),
        ("target".to_string(), optional(intent.target.as_ref().map(|target| target.artifact_id.as_str()))),
        ("inputs".to_string(), intent.inputs.clone()),
    ]))
}

impl Op {
    fn to_value_text(self) -> DslValue {
        text(match self {
            Self::Create => "create",
            Self::Update => "update",
        })
    }
}

/// ⚖️ Compares the settled intents with what was applied and names only the differences.
pub fn reconcile(document_id: &str, applied: &Applied, intents: &[Intent], context: &Context) -> Outcome {
    let mut outcome = Outcome::default();
    let mut ordered: Vec<&Intent> = intents.iter().collect();
    ordered.sort_by(|a, b| (&a.node, &a.item).cmp(&(&b.node, &b.item)));
    for intent in ordered {
        reconcile_one(document_id, applied.slots.get(&(intent.node.clone(), intent.item.clone())), intent, context, &mut outcome);
    }
    let wanted: BTreeSet<SlotKey> = intents.iter().map(|intent| (intent.node.clone(), intent.item.clone())).collect();
    for (key, slot) in &applied.slots {
        if let Some(artifact_id) = slot.artifact_id.as_ref().filter(|_| slot.owned && !wanted.contains(key) && !context.suspended.contains(&key.0)) {
            outcome.orphans.push(Orphan { node: key.0.clone(), item: key.1.clone(), artifact_id: artifact_id.clone() });
        }
    }
    outcome
}

fn reconcile_one(document_id: &str, slot: Option<&Slot>, intent: &Intent, context: &Context, outcome: &mut Outcome) {
    let (node, item) = (intent.node.clone(), intent.item.clone());
    let complete = match intent.op {
        Op::Update => intent.target.is_some() && intent.mutation.is_some(),
        Op::Create => intent.kind.is_some(),
    };
    if !complete {
        outcome.errors.push(NodeError { node, item, code: "invalid".into() });
        return;
    }
    let fresh = Slot::default();
    let slot = slot.unwrap_or(&fresh);
    let desired = input_hash(intent);
    let run = context.run.contains(&intent.node);
    let manual = intent.apply == Apply::Manual && !run;
    let creating = intent.op == Op::Create && slot.artifact_id.is_none();
    let artifact_id = match intent.op {
        Op::Update => intent.target.as_ref().map(|target| target.artifact_id.clone()),
        Op::Create => slot.artifact_id.clone(),
    };
    let send = |mutation_id: String, record: bool, outcome: &mut Outcome| {
        let op = if creating { Op::Create } else { Op::Update };
        if record {
            outcome.events.push(Event::Sent { node: node.clone(), item: item.clone(), mutation_id: mutation_id.clone(), input_hash: desired.clone(), op });
        }
        let target = intent.target.as_ref().filter(|_| intent.op == Op::Update);
        outcome.sends.push(Outgoing { node: node.clone(), item: item.clone(), op, mutation_id, inputs: intent.inputs.clone(), kind: intent.kind.clone().or_else(|| target.map(|target| target.kind.clone())), name: intent.name.clone(), space_id: target.map(|target| target.space_id.clone()), artifact_id: artifact_id.clone().filter(|_| !creating), mutation: intent.mutation.clone() });
    };
    let hold = |reason, outcome: &mut Outcome| outcome.holds.push(Hold { node: node.clone(), item: item.clone(), reason });
    let fail = |code: &str, outcome: &mut Outcome| outcome.errors.push(NodeError { node: node.clone(), item: item.clone(), code: code.into() });
    if let Some(pending) = &slot.pending {
        if context.in_flight.contains(&pending.mutation_id) {
            return hold(HoldReason::InFlight, outcome);
        }
        let same = pending.input_hash == desired;
        if same || creating {
            return match context.refused.get(&pending.mutation_id).filter(|_| !run) {
                Some(refused) => fail(local_code(*refused), outcome),
                None if !same && manual => hold(HoldReason::Manual, outcome),
                None => send(pending.mutation_id.clone(), !same, outcome),
            };
        }
    }
    let failed = slot.failed.as_ref().filter(|failure| failure.input_hash == desired);
    if let Some(failure) = failed.filter(|_| !run) {
        return fail(shared_code(failure.code), outcome);
    }
    if slot.pending.is_none() && failed.is_none() && slot.applied_hash.as_deref() == Some(desired.as_str()) {
        return;
    }
    if manual {
        return hold(HoldReason::Manual, outcome);
    }
    let mutation_id = match failed {
        Some(failure) => failure.mutation_id.clone(),
        None => {
            let mut parts = vec![text(document_id), text(&node), item_value(&item)];
            if creating {
                parts.extend([text("create"), optional(intent.kind.as_deref()), number(slot.generation)]);
            } else {
                parts.extend([optional(artifact_id.as_deref()), text(&desired), number(slot.sequence)]);
            }
            digest(&DslValue::Array(parts))
        }
    };
    send(mutation_id, true, outcome);
}
