//! 🚦️ Evaluation publication decisions, session-wired host construction, unserved kinds and per-node status JSON.

use super::*;
use neural_engine::ColdRetire;

/// 📤️ Avoids republishing unchanged evaluation bytes and tracks publication counts.
pub fn flow_eval_publication_for(session: &FlowEvalSession, retained: Option<&str>) -> FlowEvalPublication {
    let evaluated = (!session.painted_eval_json().is_empty()).then(|| session.painted_eval_json());
    let bytes = evaluated.map_or(0, str::len) as u64;
    let unchanged = retained == evaluated;
    FLOW_EVAL_PUBLICATION_COUNTERS[0].fetch_add(1, AtomicOrdering::Relaxed);
    FLOW_EVAL_PUBLICATION_COUNTERS[1].fetch_add(bytes, AtomicOrdering::Relaxed);
    if !unchanged {
        FLOW_EVAL_PUBLICATION_COUNTERS[2].fetch_add(1, AtomicOrdering::Relaxed);
        FLOW_EVAL_PUBLICATION_COUNTERS[3].fetch_add(bytes, AtomicOrdering::Relaxed);
    }
    if unchanged {
        return FlowEvalPublication::Retained;
    }
    FlowEvalPublication::Changed(evaluated.map(str::to_string))
}

/// 🧬️ Computes the extension tessellation node hash mirrored through ShellHost.
pub fn preview_tessellate_node_hash(handle: &str, tolerance_bits: u64) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    handle.hash(&mut hasher);
    tolerance_bits.hash(&mut hasher);
    hasher.finish()
}

/// 🏠 Builds a host wired to `session`'s shared cache and converged baseline, its history running under the Work of the turn `cx` that builds it; the turn owner ends the lend with [`FlowHost::settle_history_work`].
pub fn flow_host_with_session(snapshot: FlowHostSnapshot, session: &FlowEvalSession, grant: RetainedCloneGrant, cx: &semio_framework_job::StepContext<'_>) -> Result<(FlowHost, RetainedCloneProgress), (ValueError, FlowHost)> {
    let mut host = FlowHost::from_host_snapshot_with_cache(snapshot, session.neural_cache())
        .with_history_store_factory(semio_framework_artifact_flow_flow::FLOW_HISTORY_STORE_FACTORY);
    host.lend_history_work_of_turn(cx);
    install_session_baseline(host,session,grant)
}

/// 🧊️ Builds a host like [`flow_host_with_session`] outside any funded turn: no history Work is lent, so an edit on it is refused honestly (`FlowCoreError::HistoryRefused`); for probe, layout and evaluation hosts that never record undoable edits.
pub fn flow_host_with_session_cold(snapshot: FlowHostSnapshot, session: &FlowEvalSession, grant: RetainedCloneGrant) -> Result<(FlowHost, RetainedCloneProgress), (ValueError, FlowHost)> {
    let host = FlowHost::from_host_snapshot_with_cache(snapshot, session.neural_cache())
        .with_history_store_factory(semio_framework_artifact_flow_flow::FLOW_HISTORY_STORE_FACTORY);
    install_session_baseline(host,session,grant)
}

fn install_session_baseline(mut host: FlowHost, session: &FlowEvalSession, grant: RetainedCloneGrant) -> Result<(FlowHost, RetainedCloneProgress), (ValueError, FlowHost)> {
    match session.install_baseline_into(&mut host,grant){
        Ok(progress)=>{if let Some(registry)=session.operator_registry.as_ref(){host.operator_registry=Some(registry.clone());}Ok((host,progress))},
        Err(error)=>Err((error,host)),
    }
}

/// 🚧️ Lists unregistered fixture neuron kinds; a registry change can make them available.
/// Cluster boundary kinds are structural and are not inspected.
pub fn unserved_flow_operator_kinds(host_snapshot: &FlowHostSnapshot, registry: &neural::Registry) -> Vec<String> {
    let mut unserved = BTreeSet::new();
    for widget in &host_snapshot.widgets {
        if let Widget::Neuron { neuron_kind, .. } = widget {
            if registry.operator(neuron_kind).is_none() {
                unserved.insert(neuron_kind.clone());
            }
        }
    }
    unserved.into_iter().collect()
}

/// 🧭️ The topic of the typed request a guest publishes when a document names a node kind no active extension serves. The payload is the UTF-8 JSON of `$defs.onDemandRequest` (`{"kind":"node-kind","nodeKind":"brep.bool.cut"}`) in the OS engine's `🧬️schema/🧩️plugin-modules/🔣️.json`; the host answers by activating the deferred extension, whose contributions push moves the registry generation and resumes the parked window.
pub const ON_DEMAND_REQUEST_TOPIC: &str = "os.on-demand.request";

/// 🧭️ One wire request per leading namespace of `unserved`, ascending, carrying the first kind that named it — the Rust twin of the kernel's `nodeKindRequests`, pinned against the same namespace rule (`brep.bool.cut` is `brep`; an empty or padded namespace asks nothing).
pub fn on_demand_node_kind_requests(unserved: &[String]) -> Vec<String> {
    let mut first_by_namespace = std::collections::BTreeMap::new();
    for kind in unserved {
        let namespace = kind.split('.').next().unwrap_or_default();
        if !namespace.is_empty() && namespace.trim() == namespace {
            first_by_namespace.entry(namespace).or_insert(kind.as_str());
        }
    }
    first_by_namespace.into_values().map(|kind| format!("{{\"kind\":\"node-kind\",\"nodeKind\":\"{}\"}}", json_escaped(kind))).collect()
}

fn json_escaped(text: &str) -> String {
    text.chars().fold(String::with_capacity(text.len()), |mut out, character| {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            control if (control as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", control as u32)),
            other => out.push(other),
        }
        out
    })
}

fn node_eval_status_json(status: &NodeEvalStatus) -> semio_framework_pack_json::Value {
    semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(status))
}

/// 📊️ The per-node census one evaluation publishes — the ONE quantity that only ever grows inside a
/// chain, and therefore the only honest denominator a progress ratio may use
/// ([`FlowEvalSession::preview_chain_status`]).
///
/// 🌊️ `Computing` is EVERY node whose request is outstanding at its plugin right now, not the head
/// of `remaining`: a coalesced tick parks a whole topological wave, and naming one of them would
/// leave the rest of a live wave painted as merely queued.
///
/// 📈 A dirty node the walk has already passed is `Ok`, never `Stale`. `dirty` is measured against
/// the chain's FROZEN baseline — it advances only when the chain completes — so every node this
/// evaluation recomputed stays in it until the very last hop. Calling those nodes stale held
/// `nodes_done` at the count of untouched nodes for the whole evaluation: monotone, and flat at the
/// same fraction from the first hop to the last, which is a progress bar that never moves
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END). A node leaves `remaining` exactly once per chain and
/// never returns to it, which is what makes the census monotone.
/// 🖼️ `live` with every CURRENT widget it did not ANSWER filled in from `converged`.
///
/// ⚖️ An answered node has an output or a fault. `build_channel_eval_json` writes a row for every
/// widget of the document whether the walk reached it or not, so the mark of a node whose request is
/// still crossing is an EMPTY `out` with no `error` beside it — while the last converged walk did
/// produce one. A node the walk answered, including one it answered with an `error`, keeps its live
/// answer, so this can never paint over a real failure; and a node the document no longer declares is
/// never filled in at all, so switching example replaces the graph instead of painting the previous
/// example's leftovers over the new one (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
pub fn merge_unanswered_eval_entries(live: &str, converged: &str, host_snapshot: &FlowHostSnapshot) -> String {
    if converged.is_empty() || live.is_empty() || is_global_eval_error_json(live) {
        return live.to_string();
    }
    let (Ok(live_value), Ok(converged_value)) = (semio_framework_pack_json::parse(live, semio_framework_pack_json::JsonMemberPolicy::Reject), semio_framework_pack_json::parse(converged, semio_framework_pack_json::JsonMemberPolicy::Reject)) else {
        return live.to_string();
    };
    let (Some(live_map), Some(converged_map)) = (live_value.as_object(), converged_value.as_object()) else {
        return live.to_string();
    };
    let mut merged = live_map.clone();
    let mut filled = false;
    for widget in &host_snapshot.widgets {
        let id = widget_id_for(widget);
        let Some(entry) = converged_map.get(id) else { continue };
        if !eval_entry_is_unanswered(live_map.get(id)) || eval_entry_is_unanswered(Some(entry)) {
            continue;
        }
        merged.insert(id.to_string(), entry.clone());
        filled = true;
    }
    if !filled {
        return live.to_string();
    }
    semio_framework_pack_json::to_string(&semio_framework_pack_json::Value::Object(merged))
}

/// 🖼️ Whether one evaluation row carries NO answer at all — no output channel and no fault. The row
/// a budgeted walk leaves behind for a node whose extension request it parked.
fn eval_entry_is_unanswered(entry: Option<&semio_framework_pack_json::Value>) -> bool {
    let Some(entry) = entry else { return true };
    if entry.get("error").is_some() || entry.get("disabled").is_some() {
        return false;
    }
    entry.get("out").and_then(semio_framework_pack_json::Value::as_object).is_none_or(|out| out.iter().next().is_none())
}

pub fn build_flow_status_json(host:&FlowHost,remaining:&[String])->String{let wave:BTreeSet<&str>=host.pending_extension_evals.iter().map(|pending|pending.neuron_id.as_str()).collect();project_flow_status_json(&host.host_snapshot,remaining,&host.last_eval_json,&wave,|id|host.widget_blocked_ports(id))}

/// 🫆️ What an evaluation reads from a graph, its widgets and wires, as one number: camera and places do not change it.
pub fn flow_evaluation_fingerprint(snapshot:&dyn FlowSnapshotSource)->u64{
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for widget in snapshot.widgets(){semio_framework_pack_json::to_json_string(widget).hash(&mut hasher);}
    for synapse in snapshot.synapses(){semio_framework_pack_json::to_json_string(synapse).hash(&mut hasher);}
    hasher.finish()
}

/// 🚦️ Projects identical status records from borrowed original document and evaluation sources.
pub fn project_flow_status_json(host_snapshot:&dyn FlowSnapshotSource,remaining:&[String],eval_json:&str,wave:&BTreeSet<&str>,mut blocked_ports:impl FnMut(&str)->Vec<String>)->String{
    let eval = semio_framework_pack_json::parse(eval_json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_else(|_| semio_framework_pack_json::Value::Object(semio_framework_pack_json::Object::new()));
    let active = remaining.first().map(String::as_str);
    let queued: BTreeSet<&str> = remaining.iter().map(String::as_str).collect();
    let mut widgets = semio_framework_pack_json::Object::new();
    for widget in host_snapshot.widgets() {
        let id = widget_id_for(widget);
        let off = matches!(widget, Widget::Neuron { params, .. } | Widget::Cluster { params, .. } if neural_engine::disables(params));
        if off || eval.get(id).is_some_and(|entry| entry.get("disabled").is_some()) {
            widgets.insert(id.to_string(), node_eval_status_json(&NodeEvalStatus::Disabled));
            continue;
        }
        if matches!(widget, Widget::InputSlider { .. } | Widget::InputNote { .. } | Widget::InputImage { .. } | Widget::OutputPreview { .. } | Widget::OutputAction { .. } | Widget::OutputExport { .. }) {
            widgets.insert(id.to_string(), node_eval_status_json(&NodeEvalStatus::Ok));
            continue;
        }
        if let Some(entry) = eval.get(id) {
            if let Some(message) = entry.get("error").and_then(semio_framework_pack_json::Value::as_str) {
                widgets.insert(id.to_string(), node_eval_status_json(&NodeEvalStatus::Error { message: message.to_string() }));
                continue;
            }
        }
        let blocked = blocked_ports(id);
        if !blocked.is_empty() {
            widgets.insert(id.to_string(), node_eval_status_json(&NodeEvalStatus::Blocked { ports: blocked }));
            continue;
        }
        if wave.contains(id) || (wave.is_empty() && active == Some(id)) {
            widgets.insert(id.to_string(), node_eval_status_json(&NodeEvalStatus::Computing));
            continue;
        }
        if queued.contains(id) {
            widgets.insert(id.to_string(), node_eval_status_json(&NodeEvalStatus::Queued));
            continue;
        }
        widgets.insert(id.to_string(), node_eval_status_json(&NodeEvalStatus::Ok));
    }
    semio_framework_pack_json::to_string(&semio_framework_pack_json::Value::Object(widgets))
}

/// 👁️ Computes the same empty-session status projection without a mutable Host or session.
pub fn initial_flow_status_json(snapshot:&dyn FlowSnapshotSource)->String{
 let infos=HistoryFoldIndex::new();let cache=NeuralCache::new();let registry=semio_os_flow_operators::registry::flow_operator_registry();
 let remaining=FlowHost::project_pending_widget_ids(snapshot,&infos,None,None,None,registry.as_ref(),&cache);
 let mut blocked=FlowHost::project_blocked_ports(snapshot,&infos,None);
 let text=project_flow_status_json(snapshot,&remaining,"",&BTreeSet::new(),|id|blocked.of(id));neural::ColdRetire::retire_cold(cache);text
}

#[cfg(test)]
mod status_contract_tests {
    use super::*;

    #[test]
    fn current_evaluation_status_precedence() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("status-cases.json")).unwrap();
        let snapshot = FlowHostSnapshot::default();
        for case in cases.as_array().unwrap() {
            let strings = |key: &str| case[key].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_string()).collect::<Vec<_>>();
            let remaining = strings("remaining");
            let wave_owned = strings("wave");
            let wave = wave_owned.iter().map(String::as_str).collect();
            let blocked = strings("blocked");
            let actual: serde_json::Value = serde_json::from_str(&project_flow_status_json(&snapshot, &remaining, &case["evaluation"].to_string(), &wave, |id| if id == "add" { blocked.clone() } else { Vec::new() })).unwrap();
            assert_eq!(actual["add"], case["expected"], "{}", case["name"]);
            assert_eq!(actual["slider"]["status"], "ok");
        }
        snapshot.retire_cold();
    }
}
