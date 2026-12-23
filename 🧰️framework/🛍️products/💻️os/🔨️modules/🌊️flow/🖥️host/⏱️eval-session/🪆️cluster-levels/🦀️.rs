//! 🪆️ The values inside clusters, read back from the last evaluation: the asked instances of the open level are walked against the session's cache with a dispatch that
//! computes nothing, a few body runs per evaluation tick, and published as they are reached. A render only reads what the walk has published. See [`super`].

use super::*;
use super::super::eval_session_state::{FlowLevelPage, FlowLevelWalk};
use neural_engine::{broadcast_item, broadcast_rows, channel_name, collect_output_boundaries, mode_of, seed_input_boundaries, Atom, ColdRetire, EvalChannels, EvalError, Evaluator, Mode, Neuron, Value, DEFAULT_REPEAT_ROUNDS, INPUT_KIND};

const UNCACHED: &str = "flow.level.uncached";

/// 📚️ The most instances of one level a single page request fills.
pub const FLOW_LEVEL_PAGE_LIMIT: usize = 64;

/// 🍰️ The body runs of one evaluation tick's slice of a level walk.
pub const FLOW_LEVEL_SLICE: usize = 4;

fn list_of(value: Option<&Value>) -> Option<&Dictionary> {
    value.and_then(Value::as_dictionary).filter(|dictionary| dictionary.schema() == Some("list"))
}

fn item_count(list: &Dictionary) -> usize {
    list.len().saturating_sub(1)
}

fn scalar(value: &Value) -> Option<&Atom> {
    value.as_atom().or_else(|| value.as_dictionary().and_then(|dictionary| dictionary.get("value")).and_then(Value::as_atom))
}

fn declares_list(neuron: &Neuron) -> bool {
    neuron.params.get("operators").and_then(Value::as_atom).and_then(Atom::as_str).is_some_and(|operators| operators.split(',').any(|entry| entry.trim() == "list"))
}

fn indexed(mut body: Dictionary, input: &Dictionary, row: usize) -> Dictionary {
    if let Some(value) = list_of(input.get("items")).and_then(|list| list.get(&row.to_string())) {
        body = body.insert("item", value.clone()).insert("index", Value::Atom(Atom::Integer(row as i64)));
    }
    body
}

fn run(evaluator: &Evaluator<'_>, cache: &NeuralCache, infos: &HistoryFoldIndex<String, OperatorInfo>, tree: &Tree, body: Dictionary) -> Option<EvalChannels> {
    let seeds = seed_input_boundaries(tree, &body);
    body.retire_cold();
    let walked = evaluator.evaluate_channels_cached(tree, &seeds, infos, &|_, _| Err(EvalError::InvalidInput(UNCACHED.into())), cache, &std::collections::HashSet::new(), None);
    seeds.retire_cold();
    walked.ok()
}

/// 🔂️ The rounds a repeat may ask for.
fn repeat_maximum(neuron: &Neuron) -> usize {
    let maximum = neuron.params.get("maximum").and_then(scalar).and_then(|atom| match atom {
        Atom::Integer(value) => usize::try_from(*value).ok(),
        Atom::Decimal(value) => Some(*value as usize),
        _ => None,
    });
    maximum.unwrap_or(DEFAULT_REPEAT_ROUNDS).max(1)
}

/// 🧭️ The neuron `picks` names at `depth`.
fn neuron_at<'a>(tree: &'a Tree, picks: &[(String, usize, usize)], depth: usize) -> Option<&'a Neuron> {
    let (first, _, _) = picks.first()?;
    let mut neuron = tree.neurons.iter().find(|neuron| &neuron.id == first)?;
    for (id, _, _) in picks.get(1..=depth)? {
        neuron = neuron.tree.as_deref()?.neurons.iter().find(|inner| &inner.id == id)?;
    }
    Some(neuron)
}

/// 🛤️ The row prefix of the level `picks` leads to at `depth`.
fn level_path(picks: &[(String, usize, usize)], depth: usize) -> String {
    picks.iter().take(depth + 1).map(|(id, _, _)| id.as_str()).collect::<Vec<_>>().join("/")
}

impl FlowLevelWalk {
    fn new(picks: Vec<(String, usize, usize)>, count: usize) -> Self {
        Self { picks, count, origin: None, depth: 0, input: None, carry: None, row: 0, rows: Vec::new(), page: FlowLevelPage::default(), done: 0, total: 1, finished: false }
    }

    pub(super) fn retire_cold(self) {
        if let Some((tree, input)) = self.origin {
            tree.retire_cold();
            input.retire_cold();
        }
        if let Some(input) = self.input {
            input.retire_cold();
        }
        if let Some(carry) = self.carry {
            carry.retire_cold();
        }
    }

    /// 👣️ One body run towards the asked instances.
    fn step(&mut self, evaluator: &Evaluator<'_>, cache: &NeuralCache, infos: &HistoryFoldIndex<String, OperatorInfo>, tree: &Tree) {
        let Some((neuron, body)) = neuron_at(tree, &self.picks, self.depth).and_then(|neuron| Some((neuron, neuron.tree.as_deref()?))) else {
            self.finished = true;
            return;
        };
        let Some(input) = self.input.take() else {
            self.finished = true;
            return;
        };
        let last = self.depth + 1 == self.picks.len();
        let (_, item, round) = self.picks[self.depth];
        let wanted = if last { self.count } else { 1 };
        let mode = mode_of(neuron).unwrap_or(Mode::Once);
        let items = list_of(input.get("items")).map_or(0, item_count);
        let mut descend = None;
        match mode {
            Mode::Once | Mode::Each | Mode::Filter => {
                let mapped: Vec<(&str, &Dictionary)> = if mode == Mode::Each { body.neurons.iter().filter(|inner| inner.kind == INPUT_KIND && !declares_list(inner)).filter_map(|inner| list_of(input.get(channel_name(inner))).map(|list| (channel_name(inner), list))).collect() } else { Vec::new() };
                let count = match mode {
                    Mode::Filter => items,
                    Mode::Each if !mapped.is_empty() => broadcast_rows(mapped.iter().map(|(_, list)| item_count(list))),
                    _ => 1,
                };
                let start = item.min(count.saturating_sub(1));
                let end = start.saturating_add(wanted).min(count);
                let index = start + self.row;
                (self.page.items, self.page.item, self.page.rounds) = (count, start, 1);
                self.total = end - start;
                if index >= end {
                    self.finished = true;
                } else {
                    let supplied = if mode == Mode::Filter {
                        indexed(input.clone(), &input, index)
                    } else {
                        let mut supplied = input.clone();
                        for (name, list) in mapped {
                            if let Some(value) = list.get(&broadcast_item(item_count(list), index).to_string()) {
                                supplied = supplied.insert(name, value.clone());
                            }
                        }
                        supplied
                    };
                    let walked = run(evaluator, cache, infos, body, supplied);
                    self.done += 1;
                    self.row += 1;
                    match walked {
                        Some(walked) if last => {
                            self.publish(&walked, infos, body, index, index == start);
                            walked.retire_cold();
                            self.finished = start + self.row >= end;
                        }
                        Some(walked) => descend = Some(walked),
                        None => self.finished = true,
                    }
                }
            }
            Mode::Fold => {
                let start = round.min(items.saturating_sub(1));
                let end = start.saturating_add(wanted).min(items);
                (self.page.items, self.page.rounds, self.page.round) = (1, items, start);
                self.total = end;
                let row = self.row;
                if row >= end {
                    self.finished = true;
                } else {
                    let carry = self.carry.take().unwrap_or_else(|| input.clone());
                    let walked = run(evaluator, cache, infos, body, indexed(carry.clone(), &input, row));
                    self.done += 1;
                    self.row += 1;
                    let mut carry = carry;
                    match walked {
                        Some(walked) => {
                            if row >= start && last {
                                self.publish(&walked, infos, body, row, row == start);
                            }
                            if self.row < end {
                                if let Ok(out) = collect_output_boundaries(body, &walked) {
                                    if let Some(state) = out.get("state") {
                                        carry = carry.insert("state", state.clone());
                                    }
                                    out.retire_cold();
                                }
                                walked.retire_cold();
                            } else if last {
                                walked.retire_cold();
                                self.finished = true;
                            } else {
                                descend = Some(walked);
                            }
                        }
                        None => self.finished = true,
                    }
                    self.carry = Some(carry);
                }
            }
            Mode::Repeat => {
                let maximum = repeat_maximum(neuron);
                let counted = !body.neurons.iter().any(|inner| inner.kind == neural_engine::OUTPUT_KIND && channel_name(inner) == "again");
                let end = round.saturating_add(wanted).min(maximum);
                self.total = end.max(1);
                let row = self.row;
                let mut carry = self.carry.take().unwrap_or_else(|| input.clone());
                let walked = run(evaluator, cache, infos, body, carry.clone());
                self.done += 1;
                self.row += 1;
                match walked {
                    Some(walked) => {
                        let out = collect_output_boundaries(body, &walked).ok();
                        let again = row + 1 < maximum && (counted || out.as_ref().and_then(|out| out.get("again")).and_then(scalar).is_some_and(|atom| matches!(atom, Atom::Boolean(true))));
                        (self.page.items, self.page.rounds, self.page.more) = (1, row + 1 + usize::from(again), again);
                        let focus = row == round || (!again && row < round);
                        if focus || row < round {
                            self.page.round = row;
                        }
                        let stop = !again || row + 1 >= end;
                        if last && (focus || (row > round && row < end)) {
                            self.publish(&walked, infos, body, row, focus);
                        }
                        if let Some(out) = out {
                            for name in body.neurons.iter().filter(|inner| inner.kind == INPUT_KIND).map(channel_name) {
                                if let Some(value) = out.get(name) {
                                    carry = carry.insert(name, value.clone());
                                }
                            }
                            out.retire_cold();
                        }
                        if !last && focus {
                            descend = Some(walked);
                        } else {
                            walked.retire_cold();
                            self.finished = stop;
                        }
                    }
                    None => self.finished = true,
                }
                self.carry = Some(carry);
            }
        }
        let Some(walked) = descend else {
            self.input = Some(input);
            return;
        };
        input.retire_cold();
        let next = &self.picks[self.depth + 1].0;
        let merged = body.neurons.iter().find(|inner| &inner.id == next).and_then(|inner| walked.inputs.get(&inner.id).map(|supplied| supplied.merge(&inner.params)));
        walked.retire_cold();
        if let Some(carry) = self.carry.take() {
            carry.retire_cold();
        }
        self.finished = merged.is_none();
        self.input = merged;
        (self.depth, self.row, self.done, self.page) = (self.depth + 1, 0, 0, FlowLevelPage::default());
    }

    /// 📤️ Adds the rows of instance `index`: the focused one under the level's path, and each one of a page of several also under `path/#index`.
    fn publish(&mut self, walked: &EvalChannels, infos: &HistoryFoldIndex<String, OperatorInfo>, tree: &Tree, index: usize, focus: bool) {
        let path = level_path(&self.picks, self.depth);
        if focus {
            level_rows(walked, infos, tree, &path, &mut self.rows);
        }
        if self.count > 1 {
            level_rows(walked, infos, tree, &format!("{path}/#{index}"), &mut self.rows);
        }
        self.page.ready += 1;
    }
}

impl FlowEvalSession {
    /// 🎯️ Asks for `count` instances of the level `picks` leads to (one `(cluster, item, round)` per step down), from the last pick's item or round; no picks drops the
    /// walk. A new request ends an earlier cancellation. Answers whether the walk still owes ticks.
    pub fn request_cluster_level(&mut self, picks: &[(String, usize, usize)], count: usize) -> bool {
        let count = count.clamp(1, FLOW_LEVEL_PAGE_LIMIT);
        if self.state.level_walk.as_ref().is_some_and(|walk| walk.picks == picks && walk.count == count) {
            return !self.evaluation_halted() && self.state.level_walk.as_ref().is_some_and(|walk| !walk.finished);
        }
        if let Some(walk) = self.state.level_walk.take() {
            walk.retire_cold();
            self.resume_evaluation();
        }
        if picks.is_empty() {
            return false;
        }
        self.state.level_walk = Some(Box::new(FlowLevelWalk::new(picks.to_vec(), count)));
        !self.evaluation_halted()
    }

    /// 🚶️ Walks at most `slice` body runs of the requested level against the last evaluation, starting over once the cluster or what it is fed changed. A cancelled
    /// evaluation walks nothing. Answers whether more is owed.
    pub fn advance_cluster_level(&mut self, infos: &HistoryFoldIndex<String, OperatorInfo>, slice: usize) -> bool {
        if self.closing || self.evaluation_halted() {
            return false;
        }
        let Some(mut walk) = self.state.level_walk.take() else { return false };
        let mut owed = false;
        if let (Some(baseline), Some(channels), Some(cache)) = (self.state.previous_snapshot.as_deref(), self.state.previous_channels.as_deref(), self.state.neural_cache.as_ref()) {
            let tree = baseline.tree_source();
            let first = walk.picks.first().and_then(|(id, _, _)| {
                let neuron = tree.neurons.iter().find(|neuron| &neuron.id == id)?;
                Some((neuron.tree.as_deref()?, channels.inputs.get(id)?.merge(&neuron.params)))
            });
            if let Some((body, input)) = first {
                if walk.origin.as_ref().is_some_and(|(shape, supplied)| shape == body && supplied == &input) {
                    input.retire_cold();
                } else {
                    let fresh = FlowLevelWalk::new(walk.picks.clone(), walk.count);
                    std::mem::replace(&mut *walk, fresh).retire_cold();
                    walk.input = Some(input.clone());
                    walk.origin = Some((body.clone(), input));
                }
                let registry = self.state.operator_registry.clone().unwrap_or_else(semio_os_flow_operators::registry::flow_operator_registry);
                let evaluator = Evaluator::new(registry.as_ref());
                for _ in 0..slice {
                    if walk.finished {
                        break;
                    }
                    walk.step(&evaluator, cache, infos, tree);
                }
                owed = !walk.finished;
            }
        }
        self.state.level_walk = Some(walk);
        owed
    }

    /// 📖️ The published rows of the requested level and, under `cluster/inner/@`, the page shown and how far its walk is.
    pub(super) fn cluster_level_eval_entries(&self, picks: &[(String, usize, usize)], count: usize) -> Vec<(String, semio_framework_pack_json::Value)> {
        let Some((_, item, round)) = picks.last() else { return Vec::new() };
        let count = count.clamp(1, FLOW_LEVEL_PAGE_LIMIT);
        let walk = self.state.level_walk.as_deref().filter(|walk| walk.picks == picks && walk.count == count);
        let reached = walk.filter(|walk| walk.depth + 1 == picks.len());
        let page = reached.map_or(FlowLevelPage { item: *item, round: *round, ..FlowLevelPage::default() }, |walk| walk.page);
        let (done, total) = walk.map_or((0, 1), |walk| (walk.done, walk.total.max(1)));
        let halted = self.evaluation_halted();
        let mut rows = reached.map(|walk| walk.rows.clone()).unwrap_or_default();
        let number = |value: usize| semio_framework_pack_json::Value::Number((value as u64).into());
        rows.push((format!("{}/@", level_path(picks, picks.len() - 1)), semio_framework_pack_json::object([
            ("item".into(), number(page.item)),
            ("items".into(), number(page.items)),
            ("round".into(), number(page.round)),
            ("rounds".into(), number(page.rounds)),
            ("more".into(), semio_framework_pack_json::Value::Bool(page.more)),
            ("ready".into(), number(page.ready)),
            ("done".into(), number(done)),
            ("total".into(), number(total)),
            ("loading".into(), semio_framework_pack_json::Value::Bool(!halted && !walk.is_some_and(|walk| walk.finished))),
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
            if !entry.get("error").and_then(semio_framework_pack_json::Value::as_str).is_some_and(|error| error.contains(UNCACHED)) {
                rows.push((format!("{path}/{id}"), entry.clone()));
            }
        }
    }
}
