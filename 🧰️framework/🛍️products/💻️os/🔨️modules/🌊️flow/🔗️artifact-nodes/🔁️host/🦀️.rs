//! 🔁️ The host loop after an evaluation, without any effect of its own: intents from node outputs, the recorded state
//! of each node, the cycle refusal, and the requests of `os.artifact.request`.

use crate::operators::INTENT_SCHEMA;
use crate::ports::{ports, Descriptor, Direction, Field, Label, Mutation, Node};
use crate::outputs::json;
use crate::{cycles, reconcile, Applied, Context, Event, Intent, NodeError, Op, Outcome, Outgoing, Slot};
use semio_framework_value::{DslValue, FromValue, Number, ToValue};
use std::collections::BTreeMap;

/// 📮️ The topic the guest publishes its request on.
pub const REQUEST_TOPIC: &str = "os.artifact.request";

/// 🗄️ The state of one item of a node, as the node keeps it in the document.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
pub struct Record {
    pub item: Vec<u32>,
    pub slot: Slot,
}

/// 📥️ Adds the records a node keeps to the applied state.
pub fn load(applied: &mut Applied, node: &str, records: Vec<Record>) {
    applied.slots.extend(records.into_iter().map(|record| ((node.to_string(), record.item), record.slot)));
}

/// 📤️ The records `node` has to keep.
pub fn records(applied: &Applied, node: &str) -> Vec<Record> {
    applied.slots.iter().filter(|((owner, _), _)| owner == node).map(|((_, item), slot)| Record { item: item.clone(), slot: slot.clone() }).collect()
}

fn collect(node: &str, item: &mut Vec<u32>, value: &DslValue, into: &mut Vec<Intent>) {
    let Some(entries) = value.as_object() else { return };
    match value.get("$schema").and_then(DslValue::as_str) {
        Some("list") => {
            for index in 0..entries.len().saturating_sub(1) {
                if let Some(entry) = value.get(&index.to_string()) {
                    item.push(index as u32);
                    collect(node, item, entry, into);
                    item.pop();
                }
            }
        }
        Some(INTENT_SCHEMA) => {
            let mut fields: Vec<(String, DslValue)> = entries.iter().filter(|(key, _)| key != "$schema").map(|(key, entry)| (key.clone(), entry.clone())).collect();
            fields.push(("node".to_string(), DslValue::String(node.to_string())));
            fields.push(("item".to_string(), DslValue::Array(item.iter().map(|index| DslValue::Number(Number::UInt(u64::from(*index)))).collect())));
            into.extend(Intent::from_value(DslValue::Object(fields)).ok());
        }
        _ => {}
    }
}

/// 🎯️ The intents in the outputs of one evaluated write node, one per list item.
pub fn intents(node: &str, outputs: &DslValue) -> Vec<Intent> {
    let mut found = Vec::new();
    if let Some(value) = outputs.get("intent") {
        collect(node, &mut Vec::new(), value, &mut found);
    }
    found
}

/// ⚖️ Refuses the writers on a cycle, reconciles the rest and records what leaves before it leaves.
pub fn advance(document_id: &str, applied: &mut Applied, intents: Vec<Intent>, wires: &[(String, String)], reads: &[cycles::Access], context: &Context) -> Outcome {
    let writes: Vec<cycles::Access> = intents
        .iter()
        .filter_map(|intent| {
            let artifact_id = match intent.op {
                Op::Update => intent.target.as_ref().map(|target| target.artifact_id.clone()),
                Op::Create => applied.slots.get(&(intent.node.clone(), intent.item.clone())).and_then(|slot| slot.artifact_id.clone()),
            }?;
            Some(cycles::Access { node: intent.node.clone(), artifact_id })
        })
        .collect();
    let refused = cycles::refused(document_id, wires, reads, &writes);
    let (cyclic, admitted): (Vec<Intent>, Vec<Intent>) = intents.into_iter().partition(|intent| refused.contains(&intent.node));
    let mut context = context.clone();
    context.suspended.extend(refused.iter().cloned());
    let mut outcome = reconcile(document_id, applied, &admitted, &context);
    outcome.errors.extend(cyclic.into_iter().map(|intent| NodeError { node: intent.node, item: intent.item, code: "cycle".into() }));
    for event in &outcome.events {
        applied.apply(event);
    }
    outcome
}

/// ⏳️ The sends that were recorded and have no answer yet, as far as an answer needs them.
pub fn pending(applied: &Applied) -> Vec<Outgoing> {
    applied
        .slots
        .iter()
        .filter_map(|((node, item), slot)| {
            slot.pending.as_ref().map(|pending| Outgoing { node: node.clone(), item: item.clone(), op: if pending.creating { Op::Create } else { Op::Update }, mutation_id: pending.mutation_id.clone(), inputs: DslValue::Null, kind: None, name: None, space_id: None, artifact_id: None, mutation: None })
        })
        .collect()
}

fn request(request_id: &str, response_action: &str, op: &str, fields: Vec<(String, DslValue)>) -> String {
    let mut entries = vec![("requestId".to_string(), DslValue::String(request_id.into())), ("responseAction".to_string(), DslValue::String(response_action.into())), ("op".to_string(), DslValue::String(op.into()))];
    entries.extend(fields);
    json(&DslValue::Object(entries))
}

/// ✍️ The one `write` request of a run, answered with its progress before its results.
pub fn write_request(request_id: &str, response_action: &str, sends: &[Outgoing]) -> String {
    request(request_id, response_action, "write", vec![("writes".to_string(), DslValue::Array(sends.iter().map(ToValue::to_value).collect())), ("progress".to_string(), DslValue::Bool(true))])
}

/// ⏹️ The request that stops the write request `cancel_id` at its next step.
pub fn cancel_request(request_id: &str, response_action: &str, cancel_id: &str) -> String {
    request(request_id, response_action, "cancel", vec![("cancelId".to_string(), DslValue::String(cancel_id.into()))])
}

/// 🔬️ What has to be described per node: the target of a read or update node, the chosen kind of a create node.
pub fn descriptions<'a>(nodes: impl Iterator<Item = (&'a str, &'a str, &'a DslValue)>) -> BTreeMap<String, DslValue> {
    nodes
        .filter_map(|(node, operator, params)| {
            let wanted = match Node::of(operator)? {
                Node::Create => ("kind", params.get("@kind").filter(|kind| kind.as_str().is_some_and(|kind| !kind.is_empty()))?),
                _ => ("artifact", params.get("@artifact").filter(|artifact| artifact.get("artifactId").and_then(DslValue::as_str).is_some())?),
            };
            Some((node.to_string(), DslValue::object([(wanted.0.to_string(), wanted.1.clone())])))
        })
        .collect()
}

/// 📇️ The `describe` request of one node; `wanted` is its entry of [`descriptions`].
pub fn describe_request(request_id: &str, response_action: &str, wanted: &DslValue) -> String {
    request(request_id, response_action, "describe", wanted.as_object().unwrap_or_default().to_vec())
}

/// 👀️ The watching `read` request of one read node.
pub fn read_request(request_id: &str, response_action: &str, artifact: &DslValue) -> String {
    request(request_id, response_action, "read", vec![("artifact".to_string(), artifact.clone()), ("watch".to_string(), DslValue::Bool(true)), ("progress".to_string(), DslValue::Bool(true))])
}

/// 👀️ The artifacts the read and update nodes look at, as node id to reference.
pub fn targets<'a>(nodes: impl Iterator<Item = (&'a str, &'a str, &'a DslValue)>) -> BTreeMap<String, DslValue> {
    nodes
        .filter(|(_, operator, _)| matches!(Node::of(operator), Some(Node::Read | Node::Update)))
        .filter_map(|(node, _, params)| params.get("@artifact").filter(|artifact| artifact.get("artifactId").and_then(DslValue::as_str).is_some()).map(|artifact| (node.to_string(), artifact.clone())))
        .collect()
}

/// 🔀️ The watches to start and the node ids whose watch has to stop.
pub fn watch_changes(wanted: &BTreeMap<String, DslValue>, watching: &BTreeMap<String, DslValue>) -> (Vec<(String, DslValue)>, Vec<String>) {
    let start = wanted.iter().filter(|(node, artifact)| watching.get(*node) != Some(artifact)).map(|(node, artifact)| (node.clone(), artifact.clone())).collect();
    let stop = watching.keys().filter(|node| !wanted.contains_key(*node)).cloned().collect();
    (start, stop)
}

/// 🛑️ The request that ends the watch of the read request `watch_id`.
pub fn unwatch_request(request_id: &str, response_action: &str, watch_id: &str) -> String {
    request(request_id, response_action, "unwatch", vec![("watchId".to_string(), DslValue::String(watch_id.into()))])
}

/// 🧺️ The request for the artifact kinds that can be created.
pub fn kinds_request(request_id: &str, response_action: &str) -> String {
    request(request_id, response_action, "kinds", Vec::new())
}

/// 📚️ The request for the artifacts of the space.
pub fn list_request(request_id: &str, response_action: &str) -> String {
    request(request_id, response_action, "list", Vec::new())
}

fn value_type(name: Option<&str>) -> String {
    match name {
        Some("string") => "text",
        Some("number" | "integer") => "number",
        Some("boolean") => "boolean",
        _ => "dictionary",
    }
    .to_string()
}

fn label(value: Option<&DslValue>, fallback: &str) -> Label {
    let text = |language: &str| value.and_then(|label| label.get(language)).and_then(DslValue::as_str);
    let en = text("en").unwrap_or(fallback);
    Label { en: en.to_string(), de: text("de").unwrap_or(en).to_string() }
}

fn word(value: &DslValue, key: &str) -> Option<String> {
    value.get(key).and_then(DslValue::as_str).map(str::to_string)
}

fn argument(row: &DslValue) -> Option<Field> {
    let id = word(row, "id")?;
    let kind = row.get("schema").and_then(|schema| schema.get("kind")).and_then(DslValue::as_str);
    Some(Field { label: label(row.get("label"), &id), value_type: value_type(kind), required: row.get("required").and_then(DslValue::as_bool).unwrap_or(false), id })
}

/// 📇️ The descriptor in the value of a `describe` answer.
pub fn described(value: &DslValue) -> Option<Descriptor> {
    let rows = |key: &str| value.get(key).and_then(DslValue::as_array);
    let fields = rows("members")?.iter().filter_map(|member| {
        let id = word(member, "name")?;
        Some(Field { label: label(None, &id), value_type: value_type(member.get("type").and_then(DslValue::as_str)), required: false, id })
    });
    let mutations = rows("mutations")?.iter().filter_map(|mutation| {
        let id = word(mutation, "id")?;
        Some(Mutation { label: label(mutation.get("label"), &id), args: mutation.get("args")?.as_array()?.iter().filter_map(argument).collect(), id })
    });
    Some(Descriptor { kind: word(value, "kind")?, fields: fields.collect(), initial: rows("initial")?.iter().filter_map(argument).collect(), mutations: mutations.collect() })
}

/// 🔌️ The input and output port ids a node shows for its chosen target.
pub fn stamped_ports(operator: &str, descriptor: &Descriptor, mutation: Option<&str>) -> Option<(Vec<String>, Vec<String>)> {
    let node = Node::of(operator)?;
    let opened: Vec<String> = descriptor.fields.iter().map(|field| field.id.clone()).collect();
    let declared = ports(node, Some(descriptor), mutation, &opened);
    let side = |direction: Direction| declared.iter().filter(|port| port.direction == direction).map(|port| port.id.clone()).collect();
    Some((side(Direction::In), side(Direction::Out)))
}

/// 📦️ What a create or update node shows of its applied results: one value for a single item, a list for list items
/// answered one by one, and nothing while the first items are still missing.
pub fn applied_results(records: &[Record], kind: &str, space_id: &str) -> Option<(DslValue, DslValue)> {
    let text = |value: &str| DslValue::String(value.to_string());
    let answered = |record: &Record| {
        let (artifact_id, revision) = (record.slot.artifact_id.as_deref()?, record.slot.revision.as_deref()?);
        let reference = [("$schema", "artifact"), ("artifactId", artifact_id), ("kind", kind), ("pin", "live"), ("spaceId", space_id)].map(|(key, value)| (key.to_string(), text(value)));
        Some((DslValue::object(reference), text(revision)))
    };
    if let Some(record) = records.iter().find(|record| record.item.is_empty()) {
        return answered(record);
    }
    let list: Vec<(DslValue, DslValue)> = (0u32..).map_while(|index| records.iter().find(|record| record.item == [index]).and_then(answered)).collect();
    let listed = |values: Vec<DslValue>| DslValue::Object(std::iter::once(("$schema".to_string(), text("list"))).chain(values.into_iter().enumerate().map(|(index, value)| (index.to_string(), value))).collect());
    (!list.is_empty()).then(|| {
        let (artifacts, revisions) = list.into_iter().unzip();
        (listed(artifacts), listed(revisions))
    })
}

/// 🕊️ The release events of the items of `node` that no longer exist, or of all of them when `all` is set.
pub fn releases(applied: &Applied, node: &str, wanted: &[Intent], all: bool) -> Vec<Event> {
    applied
        .slots
        .iter()
        .filter(|((owner, item), slot)| owner == node && slot.owned && (all || !wanted.iter().any(|intent| intent.node == *owner && intent.item == *item)))
        .map(|((owner, item), _)| Event::Released { node: owner.clone(), item: item.clone() })
        .collect()
}
