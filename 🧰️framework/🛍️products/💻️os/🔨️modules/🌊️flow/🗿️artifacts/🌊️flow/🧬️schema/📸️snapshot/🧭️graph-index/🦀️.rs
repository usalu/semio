//! 🧭️ The widgets and wires of one borrowed flow graph by widget id, built in one pass. See [`super`].

use super::*;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

/// 🧭️ Answers what a widget is and which wires touch it without walking the graph again.
/// [`FlowGraphIndex::visits`] counts every wire handed out, so a law can bound an operation.
///
/// @see `../🧪️tests/🔬️graph-index/🧫️fixtures/🔣️.json`
pub struct FlowGraphIndex<'a> {
    widgets: BTreeMap<&'a str, &'a Widget>,
    synapses: &'a [SynapseSpec],
    inbound: BTreeMap<&'a str, Vec<usize>>,
    outbound: BTreeMap<&'a str, Vec<usize>>,
    visits: Cell<usize>,
}

impl<'a> FlowGraphIndex<'a> {
    pub fn new(widgets: &'a [Widget], synapses: &'a [SynapseSpec]) -> Self {
        let mut first = BTreeMap::new();
        for widget in widgets {
            first.entry(widget_id_for(widget)).or_insert(widget);
        }
        let (mut inbound, mut outbound) = (BTreeMap::<&str, Vec<usize>>::new(), BTreeMap::<&str, Vec<usize>>::new());
        for (at, wire) in synapses.iter().enumerate() {
            inbound.entry(wire.to.as_str()).or_default().push(at);
            outbound.entry(wire.from.as_str()).or_default().push(at);
        }
        Self { widgets: first, synapses, inbound, outbound, visits: Cell::new(0) }
    }

    pub fn visits(&self) -> usize {
        self.visits.get()
    }

    /// 🔎️ The first widget of this id.
    pub fn widget(&self, id: &str) -> Option<&'a Widget> {
        self.widgets.get(id).copied()
    }

    fn visit(&self, wire: usize) -> &'a SynapseSpec {
        self.visits.set(self.visits.get() + 1);
        &self.synapses[wire]
    }

    /// 📥️ The wires into `id`, in graph order.
    pub fn inbound<'s>(&'s self, id: &str) -> impl Iterator<Item = &'a SynapseSpec> + 's {
        self.inbound.get(id).map(Vec::as_slice).unwrap_or_default().iter().map(move |&wire| self.visit(wire))
    }

    /// 📤️ The wires out of `id`, in graph order.
    pub fn outbound<'s>(&'s self, id: &str) -> impl Iterator<Item = &'a SynapseSpec> + 's {
        self.outbound.get(id).map(Vec::as_slice).unwrap_or_default().iter().map(move |&wire| self.visit(wire))
    }

    /// 🧷️ The wires touching `id`, each once and in graph order: all a node's port layout reads.
    pub fn incident(&self, id: &str) -> Vec<SynapseSpec> {
        let slots = |side: &BTreeMap<&str, Vec<usize>>| side.get(id).map(Vec::as_slice).unwrap_or_default().to_vec();
        let mut wires = slots(&self.inbound);
        wires.extend(slots(&self.outbound));
        wires.sort_unstable();
        wires.dedup();
        wires.into_iter().map(|wire| self.visit(wire).clone()).collect()
    }

    /// 🌊️ `start`, sorted, followed by every widget its wires lead to, nearest first.
    pub fn reach(&self, mut start: Vec<String>) -> Vec<String> {
        start.sort_unstable();
        start.dedup();
        let mut seen: BTreeSet<String> = start.iter().cloned().collect();
        let mut at = 0;
        while at < start.len() {
            let next: Vec<&str> = self.outbound(&start[at]).map(|wire| wire.to.as_str()).collect();
            for to in next {
                if seen.insert(to.to_string()) {
                    start.push(to.to_string());
                }
            }
            at += 1;
        }
        start
    }

    /// 🚫️ The wires the graph draws: taken in graph order, a wire that would close a cycle over the ones already taken is left out.
    pub fn acyclic_wires(&self) -> Vec<&'a SynapseSpec> {
        let mut ids = BTreeMap::<&str, usize>::new();
        let ends: Vec<(usize, usize)> = self
            .synapses
            .iter()
            .map(|wire| {
                let next = ids.len();
                let from = *ids.entry(wire.from.as_str()).or_insert(next);
                let next = ids.len();
                (from, *ids.entry(wire.to.as_str()).or_insert(next))
            })
            .collect();
        let mut order = AcyclicOrder::new(ids.len(), &ends, &self.visits);
        self.synapses.iter().zip(ends).filter_map(|(wire, (from, to))| order.admit(from, to).then_some(wire)).collect()
    }

    /// 🗂️ The neurons that run once per item of a list: a wire reaches a channel that maps lists from an output that
    /// declares one, directly or through other such neurons.
    ///
    /// @see `🖥️host/🔌️ports/🧪️tests/🧫️fixtures/🗂️mapped-types/🔣️.json`
    pub fn list_mapped(&self, kind_infos: &HistoryFoldIndex<String, OperatorInfo>) -> BTreeSet<&'a str> {
        let operator = |id: &str| match self.widgets.get(id) {
            Some(Widget::Neuron { neuron_kind, .. }) => kind_infos.get(neuron_kind),
            _ => None,
        };
        let declared = |specs: &'_ [ChannelSpec], requested: &str, input: bool| specs.iter().position(|spec| spec.name == requested).or_else(|| (selects_default_port(requested, input) && !specs.is_empty()).then_some(0));
        let mut mapped = BTreeSet::new();
        let mut found = Vec::new();
        let mut passed = BTreeMap::<&str, Vec<&'a str>>::new();
        for wire in (0..self.synapses.len()).map(|wire| self.visit(wire)) {
            let Some(info) = operator(&wire.to) else { continue };
            if !declared(&info.inputs, &wire.to_port, true).is_some_and(|index| info.inputs[index].maps_lists()) {
                continue;
            }
            let Some(source) = operator(&wire.from) else { continue };
            let Some(index) = declared(&source.outputs, &wire.from_port, false) else { continue };
            if source.outputs[index].value_types.iter().any(|value_type| value_type == "list") {
                if mapped.insert(wire.to.as_str()) {
                    found.push(wire.to.as_str());
                }
            } else {
                passed.entry(wire.from.as_str()).or_default().push(wire.to.as_str());
            }
        }
        while let Some(node) = found.pop() {
            for to in passed.remove(node).unwrap_or_default() {
                self.visits.set(self.visits.get() + 1);
                if mapped.insert(to) {
                    found.push(to);
                }
            }
        }
        mapped
    }
}

/// 🪜️ A topological rank kept while wires are admitted one by one. It starts from the ranks of the whole graph, so a
/// graph without cycles is admitted without a search and only a wire against the ranks searches the ranks between its ends.
struct AcyclicOrder<'v> {
    rank: Vec<usize>,
    out: Vec<Vec<usize>>,
    into: Vec<Vec<usize>>,
    mark: Vec<usize>,
    pass: usize,
    visits: &'v Cell<usize>,
}

impl<'v> AcyclicOrder<'v> {
    fn new(count: usize, ends: &[(usize, usize)], visits: &'v Cell<usize>) -> Self {
        let mut next = vec![Vec::new(); count];
        for &(from, to) in ends {
            next[from].push(to);
        }
        let (mut rank, mut seen, mut free) = (vec![0; count], vec![false; count], count);
        let mut stack: Vec<(usize, usize)> = Vec::new();
        for root in 0..count {
            if seen[root] {
                continue;
            }
            seen[root] = true;
            stack.push((root, 0));
            while let Some(top) = stack.last_mut() {
                let node = top.0;
                if let Some(&to) = next[node].get(top.1) {
                    top.1 += 1;
                    visits.set(visits.get() + 1);
                    if !seen[to] {
                        seen[to] = true;
                        stack.push((to, 0));
                    }
                } else {
                    free -= 1;
                    rank[node] = free;
                    stack.pop();
                }
            }
        }
        Self { rank, out: vec![Vec::new(); count], into: vec![Vec::new(); count], mark: vec![0; count], pass: 0, visits }
    }

    /// ➕️ Takes `from -> to` unless it closes a cycle.
    fn admit(&mut self, from: usize, to: usize) -> bool {
        if from == to {
            return false;
        }
        if self.rank[from] > self.rank[to] {
            self.pass += 1;
            self.mark[to] = self.pass;
            let mut after = vec![to];
            let mut at = 0;
            while at < after.len() {
                for &next in &self.out[after[at]] {
                    self.visits.set(self.visits.get() + 1);
                    if next == from {
                        return false;
                    }
                    if self.rank[next] < self.rank[from] && self.mark[next] != self.pass {
                        self.mark[next] = self.pass;
                        after.push(next);
                    }
                }
                at += 1;
            }
            self.mark[from] = self.pass;
            let mut before = vec![from];
            at = 0;
            while at < before.len() {
                for &previous in &self.into[before[at]] {
                    self.visits.set(self.visits.get() + 1);
                    if self.rank[previous] > self.rank[to] && self.mark[previous] != self.pass {
                        self.mark[previous] = self.pass;
                        before.push(previous);
                    }
                }
                at += 1;
            }
            before.sort_unstable_by_key(|&node| self.rank[node]);
            after.sort_unstable_by_key(|&node| self.rank[node]);
            let mut ranks: Vec<usize> = before.iter().chain(&after).map(|&node| self.rank[node]).collect();
            ranks.sort_unstable();
            for (node, rank) in before.into_iter().chain(after).zip(ranks) {
                self.rank[node] = rank;
            }
        }
        self.out[from].push(to);
        self.into[to].push(from);
        true
    }
}
