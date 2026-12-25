//! 🪆️ The values inside clusters: the evaluation itself records the channels of every body run at an open level and shares them with the session. A render only reads those
//! records, so opening a level asks the next evaluation for just what is not recorded yet and closing it releases the leases. See [`super`].

use super::*;
use super::super::eval_session_state::FlowLevels;
use neural_engine::{function_tree, EvalChannels, LevelPick, LevelRecord, LevelRecorder, Value};

/// 📚️ The most instances of one level a single page request fills.
pub const FLOW_LEVEL_PAGE_LIMIT: usize = 64;

fn level_picks(picks: &[(String, usize, usize)]) -> Vec<LevelPick> {
    picks.iter().map(|(id, item, round)| LevelPick { id: id.clone(), item: *item, round: *round }).collect()
}

/// 🛤️ The row prefix of the level `picks` leads to.
fn level_path(picks: &[LevelPick]) -> String {
    picks.iter().map(|pick| pick.id.as_str()).collect::<Vec<_>>().join("/")
}

/// 🌳️ The definition the calls of `picks` run.
fn level_tree<'a>(root: &'a Tree, picks: &[LevelPick]) -> Option<&'a Tree> {
    picks.iter().try_fold(root, |scope, pick| function_tree(root, scope.neurons.iter().find(|neuron| neuron.id == pick.id)?).ok())
}

/// 🪟️ The instance shown of a level that ran `total` instances.
fn shown(pick: &LevelPick, rounds: bool, total: usize) -> usize {
    (if rounds { pick.round } else { pick.item }).min(total.saturating_sub(1))
}

/// ♻️ Whether a record made for `old` still belongs to the request `new` of `count` instances: the calls above it show the same instances, and at the end of the path it is one of the asked ones.
fn keeps(record: &LevelRecord, old: &[LevelPick], new: &[LevelPick], count: usize) -> bool {
    let depth = record.path.split('/').count() - 1;
    if depth >= new.len() || !record.path.split('/').zip(new).all(|(id, pick)| id == pick.id) || old.get(..depth) != new.get(..depth) {
        return false;
    }
    let focus = shown(&new[depth], record.rounds, record.total);
    let window = if depth + 1 == new.len() { count } else { 1 };
    record.instance >= focus && record.instance < focus.saturating_add(window)
}

impl FlowEvalSession {
    /// 🎯️ Asks for `count` instances of the level `picks` leads to (one `(cluster, item, round)` per step down), from the last pick's item or round; no picks closes the
    /// level and releases its values. A new request ends an earlier cancellation. Answers whether an evaluation is still owed.
    pub fn request_cluster_level(&mut self, picks: &[(String, usize, usize)], count: usize) -> bool {
        let count = count.clamp(1, FLOW_LEVEL_PAGE_LIMIT);
        let picks = level_picks(picks);
        if self.state.levels.as_ref().is_some_and(|levels| levels.picks == picks && levels.count == count) {
            return self.cluster_level_owed();
        }
        let former = self.state.levels.take();
        if former.is_some() {
            self.resume_evaluation();
        }
        let (old, records, settled) = former.map_or_else(Default::default, |levels| (levels.picks, levels.records, levels.settled));
        if picks.is_empty() {
            records.into_iter().for_each(LevelRecord::retire_cold);
            return false;
        }
        let mut kept = Vec::new();
        for record in records {
            if keeps(&record, &old, &picks, count) {
                kept.push(record);
            } else {
                record.retire_cold();
            }
        }
        let recorder = LevelRecorder::new(picks, count, Vec::new());
        let served = settled && recorder.covers(&kept);
        self.state.levels = Some(Box::new(FlowLevels { picks: recorder.picks, count: recorder.count, records: kept, served, settled }));
        self.cluster_level_owed()
    }

    /// 🧾️ Whether the open level still waits for an evaluation that records it.
    pub fn cluster_level_owed(&self) -> bool {
        !self.closing && !self.evaluation_halted() && self.state.levels.as_ref().is_some_and(|levels| !levels.served)
    }

    /// 📼️ What the next evaluation is asked to record, over leases of the records that match its baseline.
    pub(crate) fn level_recorder(&self, current: bool) -> Option<LevelRecorder> {
        let levels = self.state.levels.as_deref()?;
        let former = if current && levels.settled { levels.records.iter().map(LevelRecord::share).collect() } else { Vec::new() };
        Some(LevelRecorder::new(levels.picks.clone(), levels.count, former))
    }

    /// 📥️ Installs what an evaluation recorded for the current request and answers the leases it displaces.
    pub(crate) fn install_levels(&mut self, recorder: Option<LevelRecorder>, converged: bool) -> Vec<LevelRecord> {
        let Some(recorder) = recorder else { return Vec::new() };
        let LevelRecorder { count, picks, former, mut records } = recorder;
        match self.state.levels.as_deref_mut().filter(|levels| former.is_empty() && levels.picks == picks && levels.count == count) {
            Some(levels) => {
                (levels.served, levels.settled) = (true, converged);
                std::mem::replace(&mut levels.records, records)
            }
            None => {
                records.extend(former);
                records
            }
        }
    }

    /// 🧷️ Marks the records as no baseline of the session's channels any more.
    pub(crate) fn unsettle_levels(&mut self) {
        if let Some(levels) = self.state.levels.as_mut() {
            (levels.served, levels.settled) = (false, false);
        }
    }

    /// 🚮️ Releases every recorded level value.
    pub(crate) fn release_levels(&mut self) {
        if let Some(levels) = self.state.levels.take() {
            levels.records.into_iter().for_each(LevelRecord::retire_cold);
        }
    }

    /// 🫳️ Whether the open level's values rest on a held one: the outermost open cluster is held or fed by a held node.
    pub(crate) fn level_is_provisional(&self, source: &dyn FlowSnapshotSource, picks: &[(String, usize, usize)]) -> bool {
        let held = semio_os_flow_operators::artifact_nodes::ephemeral::with_memory(self.preview_cache_identity, |memory| if memory.holding { memory.held_nodes.clone() } else { Vec::new() });
        !held.is_empty() && picks.first().is_some_and(|(cluster, _, _)| semio_framework_artifact_flow_flow::FlowGraphIndex::new(source.widgets(), source.synapses()).reach(held).contains(cluster))
    }

    /// 📖️ The recorded rows of the requested level and, under `cluster/inner/@`, the page shown and how far it is recorded: the shown instance under the level's path, and
    /// each one of a page of several also under `path/#index`.
    pub(crate) fn cluster_level_eval_entries(&self, infos: &HistoryFoldIndex<String, OperatorInfo>, picks: &[(String, usize, usize)], count: usize) -> Vec<(String, semio_framework_pack_json::Value)> {
        let count = count.clamp(1, FLOW_LEVEL_PAGE_LIMIT);
        let picks = level_picks(picks);
        let Some(pick) = picks.last() else { return Vec::new() };
        let path = level_path(&picks);
        let levels = self.state.levels.as_deref().filter(|levels| levels.picks == picks && levels.count == count);
        let records: Vec<&LevelRecord> = levels.map(|levels| levels.records.iter().filter(|record| record.path == path).collect()).unwrap_or_default();
        let (total, rounds) = records.first().map_or((0, false), |record| (record.total, record.rounds));
        let first = shown(pick, rounds, total);
        let mut rows = Vec::new();
        let mut ready = 0;
        let tree = self.state.previous_snapshot.as_deref().and_then(|baseline| level_tree(baseline.tree_source(), &picks));
        if let Some(tree) = tree {
            for instance in first..first.saturating_add(count).min(total) {
                let Some(record) = records.iter().find(|record| record.instance == instance) else { continue };
                if instance == first {
                    level_rows(&record.channels, infos, tree, &path, &mut rows);
                }
                if count > 1 {
                    level_rows(&record.channels, infos, tree, &format!("{path}/#{instance}"), &mut rows);
                }
                ready += 1;
            }
        }
        let (item, items, round, rounds) = match (total, rounds) {
            (0, _) => (pick.item, 0, pick.round, 0),
            (total, true) => (0, 1, first, total),
            (total, false) => (first, total, 0, 1),
        };
        let halted = self.evaluation_halted();
        let number = |value: usize| semio_framework_pack_json::Value::Number((value as u64).into());
        rows.push((format!("{path}/@"), semio_framework_pack_json::object([
            ("item".into(), number(item)),
            ("items".into(), number(items)),
            ("round".into(), number(round)),
            ("rounds".into(), number(rounds)),
            ("more".into(), semio_framework_pack_json::Value::Bool(false)),
            ("ready".into(), number(ready)),
            ("done".into(), number(ready)),
            ("total".into(), number(total.saturating_sub(first).min(count).max(1))),
            ("loading".into(), semio_framework_pack_json::Value::Bool(!halted && !levels.is_some_and(|levels| levels.served))),
            ("halted".into(), semio_framework_pack_json::Value::Bool(halted)),
        ])));
        rows
    }
}

fn level_rows(channels: &EvalChannels, infos: &HistoryFoldIndex<String, OperatorInfo>, tree: &Tree, path: &str, rows: &mut Vec<(String, semio_framework_pack_json::Value)>) {
    let widgets = tree.neurons.iter().map(semio_os_flow_operators::bridge::neuron_to_exploded_widget).collect();
    let level = semio_framework_artifact_flow_flow::FlowHostSnapshot { schema: "flow.host_snapshot".into(), camera: semio_framework_artifact_flow_flow::CameraJson { x: 0.0, y: 0.0, zoom: 1.0 }, widgets, synapses: Vec::new(), layout: Default::default() };
    let json = semio_os_flow_operators::bridge::build_channel_eval_json(&level, channels, infos);
    level.retire_cold();
    if let Ok(parsed) = semio_framework_pack_json::parse(&json, semio_framework_pack_json::JsonMemberPolicy::Reject) {
        for (id, entry) in parsed.as_object().into_iter().flat_map(|object| object.iter()) {
            {
                let mut entry = entry.clone();
                let fault = channels.outputs.get(id).filter(|output| !neural_engine::is_disabled_answer(output)).and_then(|output| output.get(neural_engine::FAULT_KEY)).and_then(Value::as_dictionary);
                if let (semio_framework_pack_json::Value::Object(fields), Some(Ok(fault))) = (&mut entry, fault.map(|fault| semio_framework_pack_json::parse(&semio_framework_pack_json::to_json_string(fault), semio_framework_pack_json::JsonMemberPolicy::Reject))) {
                    fields.insert("fault", fault);
                }
                rows.push((format!("{path}/{id}"), entry));
            }
        }
    }
}
