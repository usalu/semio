//! 🗿️ Flow play app commands — `flow-artifact-sync`, `-answer`, `-choose`, `-release` and `flow-run-output`: the host loop
//! of the artifact nodes, their picker and the output buttons. Read content, listings and descriptors stay ephemeral and belong to one app instance. What is sent and what came back is recorded in the node's own parameters
//! on the content child, so a reload never writes twice and deleting a node releases what it created.

use crate::editor::flow::host::{flow_composed_content, flow_content_leaves_emit};
use crate::{FlowMutation, FlowSnapshot};
use flow::artifact_nodes::ports::Descriptor;
use flow::artifact_nodes::{cycles, digest, ephemeral, host, outputs, settle, Answer, Applied, Intent, LocalFailure, NodeError};
use flow::FlowEvalSession;
use semio_framework_pack_json::{parse, to_dsl_value, to_json_string, JsonMemberPolicy};
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_framework::kernel::UiDirtyScope;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_stdio_semio_flow::schema::mutations::set_node_param::SetNodeParam;
use semio_s_artifact_stdio_semio_flow::schema::mutations::SemioFlowMutation;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowNode, SemioFlowSnapshot};
use std::collections::{BTreeMap, BTreeSet};

/// 🛤️ Every command of this module is answered on the graph operation route, which holds the composed content and the document identity.
pub fn handle<Payload>(_payload: &Payload, _doc: &ArtifactView<'_, FlowSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut FlowEvalSession) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
    Ok(Emit::default())
}

/// 🔁️ The internal action that reconciles the artifact nodes with what was applied.
pub const SYNC_ACTION: &str = "flowArtifactSync";
/// 📬️ The internal action the host answers on.
pub const ANSWER_ACTION: &str = "flowArtifactAnswer";

const RECORDS: &str = "$applied";
const WRITE_REQUEST: &str = "write";
const LIST_REQUEST: &str = "list";
const KINDS_REQUEST: &str = "kinds";
const READ_REQUEST: &str = "read:";
const UNWATCH_REQUEST: &str = "unwatch:";
const DESCRIBE_REQUEST: &str = "describe:";
const CANCEL_REQUEST: &str = "cancel";

fn json(text: &str) -> Option<DslValue> {
    parse(text, JsonMemberPolicy::Reject).ok().map(|value| to_dsl_value(&value))
}

fn param<'a>(node: &'a FlowNode, key: &str) -> &'a str {
    node.params.iter().find(|param| param.key == key).map_or("", |param| param.value.as_str())
}

fn params(node: &FlowNode) -> Vec<(String, DslValue)> {
    json(param(node, "params")).and_then(|value| value.as_object().map(<[(String, DslValue)]>::to_vec)).unwrap_or_default()
}

fn entry<'a>(entries: &'a [(String, DslValue)], key: &str) -> Option<&'a DslValue> {
    entries.iter().find(|(name, _)| name == key).map(|(_, value)| value)
}

fn put(entries: &mut Vec<(String, DslValue)>, key: &str, value: DslValue) {
    match entries.iter_mut().find(|(name, _)| name == key) {
        Some(slot) => slot.1 = value,
        None => entries.push((key.to_string(), value)),
    }
}

fn artifact_nodes(content: &SemioFlowSnapshot) -> impl Iterator<Item = &FlowNode> {
    content.nodes.iter().filter(|node| param(node, "neuronKind").starts_with("artifact."))
}

fn applied(content: &SemioFlowSnapshot) -> Applied {
    let mut applied = Applied::default();
    for node in artifact_nodes(content) {
        let records = entry(&params(node), RECORDS).and_then(DslValue::as_str).and_then(json).and_then(|value| Vec::<host::Record>::from_value(value).ok());
        host::load(&mut applied, &node.id, records.unwrap_or_default());
    }
    applied
}

fn set_param(node: &FlowNode, key: &str, value: String) -> Option<SemioFlowMutation> {
    (value != param(node, key)).then(|| SemioFlowMutation::SetNodeParam(SetNodeParam { id: node.id.clone(), key: key.to_string(), value, at: None }))
}

fn targets(content: &SemioFlowSnapshot) -> BTreeMap<String, DslValue> {
    let nodes: Vec<(&FlowNode, DslValue)> = artifact_nodes(content).map(|node| (node, DslValue::Object(params(node)))).collect();
    host::targets(nodes.iter().map(|(node, params)| (node.id.as_str(), param(node, "neuronKind"), params)))
}

fn descriptions(content: &SemioFlowSnapshot) -> BTreeMap<String, DslValue> {
    let nodes: Vec<(&FlowNode, DslValue)> = artifact_nodes(content).map(|node| (node, DslValue::Object(params(node)))).collect();
    host::descriptions(nodes.iter().map(|(node, params)| (node.id.as_str(), param(node, "neuronKind"), params)))
}

fn space_id(content: &SemioFlowSnapshot, instance: u64) -> Option<String> {
    ephemeral::listing(instance).iter().filter_map(|entry| entry.get("artifact").cloned()).chain(targets(content).into_values()).find_map(|artifact| artifact.get("spaceId").and_then(DslValue::as_str).filter(|space| !space.is_empty()).map(str::to_string))
}

fn needs_listing(content: &SemioFlowSnapshot, instance: u64) -> bool {
    artifact_nodes(content).any(|node| param(node, "neuronKind") == "artifact.create") && space_id(content, instance).is_none()
}

fn needs_kinds(content: &SemioFlowSnapshot, instance: u64) -> bool {
    artifact_nodes(content).any(|node| param(node, "neuronKind") == "artifact.create") && ephemeral::kinds(instance).is_none()
}

fn artifact_key(artifact: &DslValue) -> (&str, &str) {
    let text = |name: &str| artifact.get(name).and_then(DslValue::as_str).unwrap_or_default();
    (text("spaceId"), text("artifactId"))
}

/// ✍️ One `params` write per artifact node whose records or applied results changed.
fn record_leaves(content: &SemioFlowSnapshot, applied: &Applied, instance: u64) -> Vec<SemioFlowMutation> {
    let space = space_id(content, instance);
    artifact_nodes(content)
        .filter_map(|node| {
            let records = host::records(applied, &node.id);
            if records.is_empty() {
                return None;
            }
            let mut entries = params(node);
            put(&mut entries, RECORDS, DslValue::String(to_json_string(&records)));
            let kind = entry(&entries, "@kind").and_then(DslValue::as_str).unwrap_or_default().to_string();
            entries.retain(|(key, _)| key != "@appliedArtifact" && key != "@appliedRevision");
            if let Some((artifacts, revisions)) = space.as_deref().and_then(|space| host::applied_results(&records, &kind, space)) {
                put(&mut entries, "@appliedArtifact", artifacts);
                put(&mut entries, "@appliedRevision", revisions);
            }
            set_param(node, "params", to_json_string(&DslValue::Object(entries)))
        })
        .collect()
}

fn evaluation(session: &FlowEvalSession) -> DslValue {
    json(session.eval_json()).unwrap_or(DslValue::Null)
}

fn intents(content: &SemioFlowSnapshot, evaluated: &DslValue) -> Vec<Intent> {
    artifact_nodes(content).flat_map(|node| evaluated.get(&node.id).and_then(|entry| entry.get("out")).map(|out| host::intents(&node.id, out)).unwrap_or_default()).collect()
}

/// 🗣️ Why an artifact cannot be reached, for the reasons a host names.
fn unreachable_because(reason: &str) -> (&'static str, &'static str) {
    match reason {
        "offline" => ("the hub cannot be reached; run again once you are connected", "der Hub ist nicht erreichbar; führe erneut aus, sobald du verbunden bist"),
        "signed-out" => ("sign in to reach this shared artifact", "melde dich an, um dieses geteilte Artefakt zu erreichen"),
        "session" => ("the shared artifact did not open; run again", "das geteilte Artefakt ließ sich nicht öffnen; führe erneut aus"),
        "program" => ("the program for this artifact did not load", "das Programm für dieses Artefakt ließ sich nicht laden"),
        "kind" => ("no program here can open this kind of artifact", "kein Programm hier kann diese Artefaktart öffnen"),
        "no-data-folder" => ("this device has no data folder to keep artifacts in", "dieses Gerät hat keinen Datenordner für Artefakte"),
        "archive" => ("the kept copy of the artifact could not be read", "die aufbewahrte Kopie des Artefakts ließ sich nicht lesen"),
        _ => ("the artifact cannot be reached; open it once, then run again", "das Artefakt ist nicht erreichbar; öffne es einmal und führe erneut aus"),
    }
}

fn refusal(error: &NodeError) -> Effect {
    refusal_because(error, "")
}

fn refusal_because(error: &NodeError, reason: &str) -> Effect {
    let (en, de) = match error.code.as_str() {
        "cycle" => ("would read what it writes", "würde lesen, was er schreibt"),
        "conflict" => ("the artifact changed in between", "das Artefakt wurde inzwischen geändert"),
        "target-deleted" => ("the artifact was deleted", "das Artefakt wurde gelöscht"),
        "missing-right" => ("you may not change that artifact", "du darfst dieses Artefakt nicht ändern"),
        "unavailable" => unreachable_because(reason),
        _ => ("the change was refused", "die Änderung wurde abgelehnt"),
    };
    Effect::Notify { message: format!("{}: {en} · {de}", error.node) }
}

fn emit(composed: &FlowSnapshot, leaves: Vec<SemioFlowMutation>, effects: Vec<Effect>) -> Emit<FlowMutation, NoConfigMutation> {
    let mut emit = flow_content_leaves_emit(&composed.content.child_id, leaves);
    emit.effects = effects;
    emit
}

/// 🔁️ Refuses cycles, reconciles, records and publishes the one write request; `run` names the manual node whose button was pressed.
pub fn sync_edit(run: &str, composed: &FlowSnapshot, session: &FlowEvalSession, document_id: &str) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
    let instance = session.instance_identity();
    let content = flow_composed_content(composed)?;
    let evaluated = evaluation(session);
    let wires: Vec<(String, String)> = content.edges.iter().map(|edge| (edge.from.node.clone(), edge.to.node.clone())).collect();
    let reads: Vec<cycles::Access> = artifact_nodes(&content)
        .filter(|node| param(node, "neuronKind") == "artifact.read")
        .filter_map(|node| entry(&params(node), "@artifact").and_then(|artifact| artifact.get("artifactId")).and_then(DslValue::as_str).map(|artifact_id| cycles::Access { node: node.id.clone(), artifact_id: artifact_id.to_string() }))
        .collect();
    let mut applied = applied(&content);
    let wanted = targets(&content);
    let described = descriptions(&content);
    let found = intents(&content, &evaluated);
    let (outcome, started, stopped, unseen, asked, stale) = ephemeral::with_memory(instance, |memory| {
        let (started, stopped) = host::watch_changes(&wanted, &memory.watching);
        let unseen: Vec<DslValue> = memory.watching.values().filter(|old| !wanted.values().any(|artifact| artifact_key(artifact) == artifact_key(old))).cloned().collect();
        memory.watching = wanted.clone();
        memory.opening.retain(|node| wanted.contains_key(node));
        let ids: BTreeMap<String, String> = described.iter().map(|(node, wanted)| (node.clone(), format!("{DESCRIBE_REQUEST}{node}:{}", digest(wanted)))).collect();
        let asked: Vec<(String, DslValue)> = described.iter().filter(|(node, _)| memory.described.get(*node) != ids.get(*node)).map(|(node, wanted)| (ids[node].clone(), wanted.clone())).collect();
        let stale: Vec<String> = memory.described.iter().filter(|(node, id)| ids.get(*node) != Some(*id)).map(|(node, _)| node.clone()).collect();
        memory.described = ids;
        let mut context = memory.context.clone();
        context.run = Some(run.to_string()).filter(|run| !run.is_empty()).into_iter().collect();
        let outcome = host::advance(document_id, &mut applied, found, &wires, &reads, &context);
        for send in &outcome.sends {
            memory.context.refused.remove(&send.mutation_id);
            memory.context.in_flight.push(send.mutation_id.clone());
        }
        if !outcome.sends.is_empty() {
            memory.progress = None;
            memory.cancelled = false;
        }
        (outcome, started, stopped, unseen, asked, stale)
    });
    for artifact in &unseen {
        let (space, artifact_id) = artifact_key(artifact);
        ephemeral::forget(instance, space, artifact_id);
    }
    for node in &stale {
        ephemeral::describe(instance, node, None);
    }
    let mut effects: Vec<Effect> = outcome.errors.iter().map(refusal).collect();
    effects.extend(outcome.orphans.iter().map(|orphan| Effect::Notify { message: format!("{}: an artifact is left over, release it · ein Artefakt ist übrig, gib es frei", orphan.node) }));
    effects.extend(stopped.iter().map(|node| publish(host::unwatch_request(&format!("{UNWATCH_REQUEST}{node}"), ANSWER_ACTION, &format!("{READ_REQUEST}{node}")))));
    effects.extend(started.iter().map(|(node, artifact)| publish(host::read_request(&format!("{READ_REQUEST}{node}"), ANSWER_ACTION, artifact))));
    effects.extend(asked.iter().map(|(request_id, wanted)| publish(host::describe_request(request_id, ANSWER_ACTION, wanted))));
    if needs_listing(&content, instance) {
        effects.push(publish(host::list_request(LIST_REQUEST, ANSWER_ACTION)));
    }
    if needs_kinds(&content, instance) {
        effects.push(publish(host::kinds_request(KINDS_REQUEST, ANSWER_ACTION)));
    }
    if !outcome.sends.is_empty() {
        effects.push(publish(host::write_request(WRITE_REQUEST, ANSWER_ACTION, &outcome.sends)));
    }
    Ok(emit(composed, record_leaves(&content, &applied, instance), effects))
}

fn publish(request: String) -> Effect {
    Effect::PublishEvent { topic: host::REQUEST_TOPIC.to_string(), payload: request.into_bytes() }
}

fn refreshed(composed: &FlowSnapshot, leaves: Vec<SemioFlowMutation>, effects: Vec<Effect>) -> Emit<FlowMutation, NoConfigMutation> {
    let mut emit = emit(composed, leaves, effects);
    emit.ui_scope = UiDirtyScope::Full;
    emit
}

fn port_leaves(content: &SemioFlowSnapshot, node_id: &str, mutation: Option<&str>, descriptor: &Descriptor) -> Vec<SemioFlowMutation> {
    content
        .nodes
        .iter()
        .filter(|node| node.id == node_id)
        .flat_map(|node| {
            let chosen = mutation.map(str::to_string).or_else(|| entry(&params(node), "@mutation").and_then(DslValue::as_str).map(str::to_string));
            let stamped = host::stamped_ports(param(node, "neuronKind"), descriptor, chosen.as_deref());
            stamped.into_iter().flat_map(move |(inputs, outputs)| [set_param(node, "inputPorts", to_json_string(&inputs)), set_param(node, "outputPorts", to_json_string(&outputs))]).flatten()
        })
        .collect()
}

/// 👁️ Keeps a watched snapshot ephemeral for this instance, or drops it once it may not be seen.
fn read_edit(node_id: &str, payload: &FlowArtifactAnswer, composed: &FlowSnapshot, instance: u64) -> Emit<FlowMutation, NoConfigMutation> {
    let Some(target) = ephemeral::with_memory(instance, |memory| {
        memory.signature.clear();
        memory.watching.get(node_id).cloned()
    }) else {
        return Emit::default();
    };
    let (space, artifact_id) = artifact_key(&target);
    let opening = payload.ok && !payload.progress.is_empty();
    ephemeral::with_memory(instance, |memory| if opening { memory.opening.insert(node_id.to_string()); } else { memory.opening.remove(node_id); });
    if opening {
        return refreshed(composed, Vec::new(), Vec::new());
    }
    if !payload.ok {
        ephemeral::forget(instance, space, artifact_id);
        if payload.code == "missing-right" {
            ephemeral::describe(instance, node_id, None);
        }
        return refreshed(composed, Vec::new(), vec![refusal_because(&NodeError { node: node_id.to_string(), item: Vec::new(), code: payload.code.clone() }, &payload.reason)]);
    }
    let Some(snapshot) = json(&payload.value) else { return Emit::default() };
    let (Some(revision), Some(value)) = (snapshot.get("revision").and_then(DslValue::as_str), snapshot.get("content")) else { return Emit::default() };
    if snapshot.get("artifact").is_some_and(|artifact| artifact_key(artifact).1 != artifact_id) {
        return Emit::default();
    }
    ephemeral::receive(instance, space, artifact_id, revision, value.clone());
    refreshed(composed, Vec::new(), Vec::new())
}

/// 📇️ Takes what the host declares about the target of one node and stamps the ports it gives the node.
fn describe_edit(node_id: &str, payload: &FlowArtifactAnswer, composed: &FlowSnapshot, content: &SemioFlowSnapshot, instance: u64) -> Emit<FlowMutation, NoConfigMutation> {
    if !ephemeral::with_memory(instance, |memory| memory.described.get(node_id) == Some(&payload.request_id)) {
        return Emit::default();
    }
    let descriptor = json(&payload.value).filter(|_| payload.ok).and_then(|value| host::described(&value));
    ephemeral::describe(instance, node_id, descriptor.clone());
    match descriptor {
        Some(descriptor) => refreshed(composed, port_leaves(content, node_id, None, &descriptor), Vec::new()),
        None => refreshed(composed, Vec::new(), vec![refusal_because(&NodeError { node: node_id.to_string(), item: Vec::new(), code: payload.code.clone() }, &payload.reason)]),
    }
}

/// 📬️ Takes one answer of the host: a listing, a watched snapshot, a descriptor, or the progress and results of a write.
/// Answers that are late or repeated change nothing.
pub fn answer_edit(payload: &FlowArtifactAnswer, composed: &FlowSnapshot, instance: u64) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
    let content = flow_composed_content(composed)?;
    if let Some(node_id) = payload.request_id.strip_prefix(READ_REQUEST) {
        return Ok(read_edit(node_id, payload, composed, instance));
    }
    if let Some((node_id, _)) = payload.request_id.strip_prefix(DESCRIBE_REQUEST).and_then(|rest| rest.rsplit_once(':')) {
        return Ok(describe_edit(node_id, payload, composed, &content, instance));
    }
    if payload.request_id == LIST_REQUEST {
        let entries = json(&payload.value).and_then(|value| value.as_array().map(<[DslValue]>::to_vec));
        let effects = match entries {
            Some(entries) if payload.ok => {
                ephemeral::receive_listing(instance, entries);
                Vec::new()
            }
            _ => {
                if payload.code == "missing-right" {
                    ephemeral::revoke(instance);
                }
                vec![refusal(&NodeError { node: LIST_REQUEST.to_string(), item: Vec::new(), code: payload.code.clone() })]
            }
        };
        return Ok(refreshed(composed, record_leaves(&content, &applied(&content), instance), effects));
    }
    if payload.request_id == KINDS_REQUEST {
        let kinds = json(&payload.value).and_then(|value| Vec::<String>::from_value(value).ok());
        return Ok(match kinds {
            Some(kinds) if payload.ok => {
                ephemeral::receive_kinds(instance, kinds);
                refreshed(composed, Vec::new(), Vec::new())
            }
            _ => refreshed(composed, Vec::new(), vec![refusal(&NodeError { node: KINDS_REQUEST.to_string(), item: Vec::new(), code: payload.code.clone() })]),
        });
    }
    if payload.request_id != WRITE_REQUEST {
        return Ok(Emit::default());
    }
    if let Some(progress) = json(&payload.progress) {
        let count = |key: &str| progress.get(key).and_then(DslValue::as_f64).map_or(0, |value| value as u64);
        let opening = progress.get("phase").and_then(DslValue::as_str) == Some("opening");
        ephemeral::with_memory(instance, |memory| {
            memory.progress = Some((count("done"), count("total")));
            memory.opening_write = opening;
        });
        return Ok(refreshed(composed, Vec::new(), Vec::new()));
    }
    let mut applied = applied(&content);
    let pending = host::pending(&applied);
    let answers: Vec<Answer> = json(&payload.value).and_then(|value| Vec::<Answer>::from_value(value).ok()).unwrap_or_default();
    let settlement = settle(&pending, &answers);
    let effects = ephemeral::with_memory(instance, |memory| {
        let answered: BTreeSet<&str> = if payload.ok && !memory.cancelled { answers.iter().map(|answer| answer.mutation_id.as_str()).collect() } else { pending.iter().map(|send| send.mutation_id.as_str()).collect() };
        memory.context.in_flight.retain(|id| !answered.contains(id.as_str()));
        memory.signature.clear();
        memory.progress = None;
        memory.opening_write = false;
        if !payload.ok {
            let failure = if payload.code == "missing-right" { LocalFailure::MissingRight } else { LocalFailure::Unavailable };
            memory.context.refused.extend(pending.iter().map(|send| (send.mutation_id.clone(), failure)));
        }
        if std::mem::take(&mut memory.cancelled) {
            let handled: BTreeSet<&str> = answers.iter().map(|answer| answer.mutation_id.as_str()).collect();
            memory.context.refused.extend(pending.iter().filter(|send| !handled.contains(send.mutation_id.as_str())).map(|send| (send.mutation_id.clone(), LocalFailure::Unavailable)));
        }
        memory.context.refused.extend(settlement.refused.clone());
        match payload.ok {
            true => answers
                .iter()
                .filter(|answer| answer.code.as_deref() == Some("unavailable"))
                .filter_map(|answer| pending.iter().find(|send| send.mutation_id == answer.mutation_id).map(|send| refusal_because(&NodeError { node: send.node.clone(), item: send.item.clone(), code: "unavailable".to_string() }, answer.reason.as_deref().unwrap_or_default())))
                .collect(),
            false => pending.iter().map(|send| refusal_because(&NodeError { node: send.node.clone(), item: send.item.clone(), code: payload.code.clone() }, &payload.reason)).collect(),
        }
    });
    for event in &settlement.events {
        applied.apply(event);
    }
    Ok(refreshed(composed, record_leaves(&content, &applied, instance), effects))
}

/// 🎯️ One choice made in a row: the target artifact, the kind to create, its name, the mutation, the apply mode, loading the
/// listing or cancelling the write under way.
pub fn choose_edit(payload: &FlowArtifactChoose, composed: &FlowSnapshot, instance: u64) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
    if payload.field == "cancel-read" {
        ephemeral::with_memory(instance, |memory| memory.opening.remove(&payload.widget_id));
        return Ok(refreshed(composed, Vec::new(), vec![publish(host::unwatch_request(&format!("{UNWATCH_REQUEST}{}", payload.widget_id), ANSWER_ACTION, &format!("{READ_REQUEST}{}", payload.widget_id)))]));
    }
    if payload.field == "list" {
        ephemeral::with_memory(instance, |memory| {
            memory.watching.clear();
            memory.signature.clear();
        });
        return Ok(emit(composed, Vec::new(), vec![publish(host::list_request(LIST_REQUEST, ANSWER_ACTION)), publish(host::kinds_request(KINDS_REQUEST, ANSWER_ACTION))]));
    }
    if payload.field == "cancel" {
        ephemeral::with_memory(instance, |memory| memory.cancelled = true);
        return Ok(refreshed(composed, Vec::new(), vec![publish(host::cancel_request(CANCEL_REQUEST, ANSWER_ACTION, WRITE_REQUEST))]));
    }
    let content = flow_composed_content(composed)?;
    let refuse = |code: &str, message: String| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message);
    let node = artifact_nodes(&content).find(|node| node.id == payload.widget_id).ok_or_else(|| refuse("mutation.target-missing", format!("flowArtifactChoose found no artifact node \"{}\"", payload.widget_id)))?;
    let mut entries = params(node);
    let mut leaves = Vec::new();
    match payload.field.as_str() {
        "artifact" => {
            let artifact = json(&payload.value).filter(|artifact| artifact.get("artifactId").is_some()).ok_or_else(|| refuse("flow.artifact-invalid", "Not an artifact reference · Kein Artefaktverweis".to_string()))?;
            put(&mut entries, "@artifact", artifact);
            leaves.extend(["inputPorts", "outputPorts"].into_iter().filter_map(|key| set_param(node, key, "[]".to_string())));
        }
        "kind" => {
            put(&mut entries, "@kind", DslValue::String(payload.value.clone()));
            entries.retain(|(key, _)| key != "@mutation");
            leaves.extend(["inputPorts", "outputPorts"].into_iter().filter_map(|key| set_param(node, key, "[]".to_string())));
            if entry(&entries, "@name").is_none() {
                put(&mut entries, "@name", DslValue::String(format!("{} {}", payload.value, node.id)));
            }
        }
        "mutation" => {
            put(&mut entries, "@mutation", DslValue::String(payload.value.clone()));
            if let Some(descriptor) = ephemeral::descriptor(instance, &node.id) {
                leaves.extend(port_leaves(&content, &node.id, Some(&payload.value), &descriptor));
            }
        }
        "apply" | "name" => put(&mut entries, &format!("@{}", payload.field), DslValue::String(payload.value.clone())),
        other => return Err(refuse("flow.artifact-field-unknown", format!("flowArtifactChoose knows no field \"{other}\""))),
    }
    leaves.extend(set_param(node, "params", to_json_string(&DslValue::Object(entries))));
    Ok(refreshed(composed, leaves, Vec::new()))
}

/// 🕊️ Stops managing created artifacts: the left-over items, else all of them, after which the node waits for its button.
pub fn release_edit(widget_id: &str, composed: &FlowSnapshot, session: &FlowEvalSession) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
    let content = flow_composed_content(composed)?;
    let mut applied = applied(&content);
    let wanted = intents(&content, &evaluation(session));
    let mut events = host::releases(&applied, widget_id, &wanted, false);
    let everything = events.is_empty();
    if everything {
        events = host::releases(&applied, widget_id, &wanted, true);
    }
    for event in &events {
        applied.apply(event);
    }
    let mut leaves = record_leaves(&content, &applied, session.instance_identity());
    if everything {
        for leaf in &mut leaves {
            let SemioFlowMutation::SetNodeParam(write) = leaf else { continue };
            let Some(mut entries) = json(&write.value).and_then(|value| value.as_object().map(<[(String, DslValue)]>::to_vec)) else { continue };
            if write.id == widget_id {
                put(&mut entries, "@apply", DslValue::String("manual".to_string()));
                write.value = to_json_string(&DslValue::Object(entries));
            }
        }
    }
    Ok(refreshed(composed, leaves, Vec::new()))
}

/// ⏰️ The sync the host has to dispatch after an evaluation, only when what it would do differs from what was last seen.
pub fn pending_sync(composed: &FlowSnapshot, session: &FlowEvalSession) -> Option<Effect> {
    let instance = session.instance_identity();
    let content = flow_composed_content(composed).ok()?;
    let found = intents(&content, &evaluation(session));
    let wanted = DslValue::Object(targets(&content).into_iter().collect());
    let described = DslValue::Object(descriptions(&content).into_iter().collect());
    let listing = needs_listing(&content, instance) || needs_kinds(&content, instance);
    let present = artifact_nodes(&content).next().is_some();
    ephemeral::with_memory(instance, |memory| {
        if !present && memory.watching.is_empty() {
            return None;
        }
        let signature = format!("{}{}{}{listing}", to_json_string(&found), to_json_string(&wanted), to_json_string(&described));
        (memory.signature != signature).then(|| {
            memory.signature = signature;
            Effect::DispatchAction { req: semio_plugin::RequestId(0), action: SYNC_ACTION.into(), args: None, delay_ms: 0 }
        })
    })
}

/// 📤️ What the button of an output node does: the export node downloads its input, the action node dispatches its action.
pub fn run_output(widget_id: &str, composed: &FlowSnapshot, session: &FlowEvalSession) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
    let content = flow_composed_content(composed)?;
    let refuse = |code: &str, message: String| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message);
    let node = content.nodes.iter().find(|node| node.id == widget_id).ok_or_else(|| refuse("mutation.target-missing", format!("flowRunOutput found no widget \"{widget_id}\"")))?;
    let evaluated = evaluation(session);
    let mut wired: Vec<(String, DslValue)> = Vec::new();
    for edge in content.edges.iter().filter(|edge| edge.to.node == widget_id) {
        let Some(out) = evaluated.get(&edge.from.node).and_then(|result| result.get("out")) else { continue };
        let sent = if out.as_object().is_some() { out.get(&edge.from.port) } else { Some(out) };
        let sent = sent.ok_or_else(|| refuse("flow.output-port-missing", format!("The connected output \"{0}\" no longer exists · Der verbundene Ausgang \"{0}\" existiert nicht mehr", edge.from.port)))?;
        put(&mut wired, &edge.to.port, sent.clone());
    }
    let value = match wired.len() {
        0 => None,
        1 => Some(wired.remove(0).1),
        _ => Some(DslValue::Object(wired)),
    };
    let refused = |refusal: outputs::Refusal, format: &str| {
        let text = refusal.label(format);
        refuse(refusal.code(), format!("{} · {}", text.en, text.de))
    };
    let effect = match node.kind.as_str() {
        "outputExport" => {
            let value = value.ok_or_else(|| refuse("flow.output-empty", "Connect a value first · Verbinde zuerst einen Wert".to_string()))?;
            let format = param(node, "format");
            let file = outputs::export(format, widget_id, &value).map_err(|refusal| refused(refusal, format))?;
            Effect::DownloadMediaExport { filename: file.filename, mime_type: file.mime_type, data: file.data, encoding: file.encoding }
        }
        "outputAction" => {
            let action = outputs::action(param(node, "action"), value.as_ref()).map_err(|refusal| refused(refusal, ""))?;
            Effect::DispatchAction { req: semio_plugin::RequestId(0), action: action.action, args: Some(action.args), delay_ms: 0 }
        }
        other => return Err(refuse("flow.output-unsupported", format!("flowRunOutput cannot run a {other} node"))),
    };
    Ok(Emit { effects: vec![effect], ..Default::default() })
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[derive(semio_framework_value::RetireOwned)]
pub struct FlowArtifactSync {
    pub run: String,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[derive(semio_framework_value::RetireOwned)]
pub struct FlowArtifactAnswer {
    pub request_id: String,
    pub ok: bool,
    pub value: String,
    pub code: String,
    pub reason: String,
    pub progress: String,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[derive(semio_framework_value::RetireOwned)]
pub struct FlowRunOutput {
    pub widget_id: String,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[derive(semio_framework_value::RetireOwned)]
pub struct FlowArtifactChoose {
    pub widget_id: String,
    pub field: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[derive(semio_framework_value::RetireOwned)]
pub struct FlowArtifactRelease {
    pub widget_id: String,
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
