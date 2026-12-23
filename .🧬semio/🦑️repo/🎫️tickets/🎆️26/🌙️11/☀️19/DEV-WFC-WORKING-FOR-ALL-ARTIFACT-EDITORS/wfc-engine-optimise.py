# 🚀️ Pending solver optimisation of the wfc engine, not yet applied: run once from the repository root, after the baseline benchmark. See engine-production.md.
import glob,os,re
os.chdir("✏️s/🔌️plugins/🀄️wfc/⚙️engine")
def path(suffix,base="💼️job"):
    m=[p for p in glob.glob(base+"/*/🦀️.rs") if re.sub(r"^[^a-z]+","",p.split("/")[-2])==suffix]
    assert len(m)==1,(suffix,m); return m[0]
files={k:path(s) for k,s in dict(persist="persistent-state-and-materialization",job="job-struct-and-preview",queue="job-queues-patterns-and-initialize",prop="job-propagate-backtrack-and-checkpoint",restore="restore-job-state-and-resume",rrun="restore-job-run-and-interactive-job",run="job-run-and-interactive-job",proto="protocol-and-determinism").items()}
files["mod"]="💼️job/🦀️.rs"
files["bitset"]=glob.glob("*bitset/🦀️.rs")[0]
text={k:open(v).read() for k,v in files.items()}
def sub(k,old,new,count=1):
    assert text[k].count(old)==count,(k,old,text[k].count(old))
    text[k]=text[k].replace(old,new)
def between(k,start,end,new):
    s=text[k]; a=s.index(start); b=s.index(end,a); text[k]=s[:a]+new+s[b:]

sub("bitset","""    /// 🎭️ Iterates set bits in ascending order""","""    /// 🎭️ Lowest set bit at or after `from`, the resumable form of [`PatternSet::iter_ones`].
    #[inline]
    pub fn next_set(&self, from: usize) -> Option<PatternId> {
        let mut index = from / 64;
        let mut word = *self.words.get(index)? & (u64::MAX << (from % 64));
        while word == 0 {
            index += 1;
            word = *self.words.get(index)?;
        }
        Some(PatternId::from_index(index * 64 + word.trailing_zeros() as usize))
    }

    /// 🎭️ Iterates set bits in ascending order""")

sub("mod","use std::cmp::Ordering;\nuse std::collections::{BinaryHeap, VecDeque};","use std::collections::VecDeque;")
sub("mod","""#[path = "📚️persistent-state-and-materialization/🦀️.rs"]""","""#[path = "🌡️entropy-queue/🦀️.rs"]
mod entropy_queue;
use entropy_queue::EntropyQueue;

#[path = "📚️persistent-state-and-materialization/🦀️.rs"]""")
sub("mod","ChoiceCursor, ChoicePhase, CommitBuild, Decision, EntropyEntry, InitCursor,\n    InitPhase, Removal, WfcState,","ChoiceCursor, ChoicePhase, CommitBuild, Decision, InitCursor,\n    Removal, WfcState,")
sub("mod","PREVIEW_TIME_INTERVAL_MS, PREVIEW_UNIT_INTERVAL,","PREVIEW_TIME_INTERVAL_MS, PREVIEW_UNIT_INTERVAL, UNIT_PATTERNS, UNIT_ROW_WORDS,")
sub("proto","pub(super) const PREVIEW_ITEM_LIMIT: usize = 256;","""pub(super) const PREVIEW_ITEM_LIMIT: usize = 256;

/// 📦️ Most patterns, trail entries or removals one solver unit handles.
pub(super) const UNIT_PATTERNS: usize = 64;

/// 📦️ Most relation-row words one solver unit folds into an arc's support.
pub(super) const UNIT_ROW_WORDS: usize = 1024;""")

between("persist","#[derive(Clone, Copy, Debug, Eq)]\npub(super) struct EntropyEntry","#[derive(Clone, Copy, Debug)]\npub(super) enum ChoicePhase","""semio_framework_value::artifact_retire_leaf!(Removal, Decision);

#[derive(Clone, Debug, Default, semio_framework_value::RetireOwned)]
pub(super) struct InitCursor {
    pub(super) pattern: usize,
    pub(super) required: Option<PatternId>,
    pub(super) domain: Option<PatternSet>,
    pub(super) count: u32,
    pub(super) weight_sum: f64,
    pub(super) weighted_log_sum: f64,
}

""")
between("persist","#[derive(Clone, Debug, semio_framework_value::RetireOwned)]\npub(super) struct ArcCursor","#[derive(Clone, Debug, semio_framework_value::RetireOwned)]\npub(super) struct WfcState","""#[derive(Clone, Copy, Debug)]
pub(super) struct ArcTarget {
    pub(super) node: NodeId,
    pub(super) relation: RelationId,
    pub(super) source_word: usize,
    pub(super) source_bits: u64,
    pub(super) gathered: bool,
    pub(super) restrict_word: usize,
    pub(super) removed: u64,
    pub(super) removed_word: usize,
    pub(super) changed: bool,
}

semio_framework_value::artifact_retire_leaf!(ArcTarget);

#[derive(Clone, Debug, semio_framework_value::RetireOwned)]
pub(super) struct ArcCursor {
    pub(super) source: NodeId,
    pub(super) raw_index: usize,
    pub(super) raw_bound: usize,
    pub(super) target: Option<ArcTarget>,
}

""")
sub("persist","    pub(super) revisions: Vec<u64>,\n","")
sub("persist","    pub(super) arc_cursor: Option<ArcCursor>,\n","    pub(super) arc_cursor: Option<ArcCursor>,\n    pub(super) support: Vec<u64>,\n")
sub("persist","    pub(super) entropy_heap: BinaryHeap<EntropyEntry>,","    pub(super) entropy_heap: EntropyQueue,")

sub("job","            revisions: Vec::new(),\n","")
sub("job","            arc_cursor: None,\n","            arc_cursor: None,\n            support: Vec::new(),\n")
sub("job","            entropy_heap: BinaryHeap::new(),","            entropy_heap: EntropyQueue::default(),")
sub("job","        let node_count = topology.node_count();\n        assert!","        let node_count = topology.node_count();\n        let mut fixed = fixed;\n        fixed.sort_by_key(|&(node, _)| node);\n        assert!")

between("queue","    pub(super) fn push_entropy(","    fn change_count(","""    pub(super) fn push_entropy(&mut self, node: NodeId) {
        if self.state.domain_counts[node.index()] > 1 && self.state.observes(node) {
            let key = self.observe_key(node).to_bits();
            self.state.entropy_heap.set(node, key);
        } else {
            self.state.entropy_heap.remove(node);
        }
    }

""")
between("queue","    pub(super) fn initialize_one(","    pub(super) fn find_slot(","""    pub(super) fn initialize_one(&mut self) {
        if self.state.init_node == self.topology.node_count() {
            self.state.stage = WfcStage::PropagateCompatibilityEdge;
            return;
        }
        let node = NodeId::from_index(self.state.init_node);
        if self.state.init_cursor.domain.is_none() {
            let domain = match self.initial_domains.as_mut() {
                Some(initial) => std::mem::replace(&mut initial[self.state.init_node], PatternSet::new_empty(0)),
                None => PatternSet::new_full(self.model.pattern_count()),
            };
            assert_eq!(domain.len(), self.model.pattern_count());
            self.state.restrictions_digest = (0..domain.word_count()).fold(self.state.restrictions_digest, |digest, word| fold_input_digest(digest, domain.word(word)));
            let first = self.fixed.partition_point(|&(fixed, _)| fixed < node);
            for &(fixed, pattern) in &self.fixed[first..] {
                if fixed != node {
                    break;
                }
                if self.state.init_cursor.required.is_some_and(|required| required != pattern) {
                    self.state.contradiction = Some(node);
                }
                self.state.init_cursor.required = Some(pattern);
            }
            self.state.init_cursor.domain = Some(domain);
        }
        let cursor = &mut self.state.init_cursor;
        let domain = cursor.domain.as_mut().expect("initial domain");
        let weights = self.model.weights();
        for _ in 0..UNIT_PATTERNS {
            let Some(pattern) = domain.next_set(cursor.pattern) else {
                cursor.pattern = self.model.pattern_count();
                break;
            };
            cursor.pattern = pattern.index() + 1;
            if cursor.required.is_some_and(|required| required != pattern) {
                domain.set(pattern, false);
            } else {
                cursor.count += 1;
                cursor.weight_sum += weights.w(pattern);
                cursor.weighted_log_sum += weights.w_ln_w(pattern);
            }
        }
        if domain.next_set(cursor.pattern.min(self.model.pattern_count())).is_some() {
            return;
        }
        let cursor = std::mem::take(&mut self.state.init_cursor);
        self.state.domains.push(cursor.domain.expect("measured domain"));
        if cursor.count == 1 {
            if let Some(pattern) = self.state.domains.last().and_then(|domain| domain.first_set()) {
                self.note_visible(node, pattern, false);
            }
        }
        self.state.domain_counts.push(cursor.count);
        self.mark_changed(node);
        self.state.domain_weight_sums.push(cursor.weight_sum);
        self.state.domain_weighted_log_sums.push(cursor.weighted_log_sum);
        self.state.singleton_count += usize::from(cursor.count == 1);
        self.state.empty_count += usize::from(cursor.count == 0);
        if self.state.scoped && cursor.count == 1 && self.state.scope_marks[node.index()] {
            self.state.scope_open -= 1;
        }
        self.state.queued_marks.push(0);
        if cursor.count == 0 {
            self.state.contradiction = Some(node);
        }
        self.push_queue(node);
        self.push_entropy(node);
        self.state.init_node += 1;
    }

""")
between("queue","    pub(super) fn find_slot(","    pub(super) fn choose_one(","""    pub(super) fn find_slot(&mut self) {
        while let Some(node) = self.state.entropy_heap.pop() {
            if self.state.domain_counts[node.index()] > 1 {
                self.state.active_slot = Some(node);
                self.state.stage = WfcStage::ChooseCandidate;
                return;
            }
        }
        self.state.stage = if self.state.goal_reached() { WfcStage::Complete } else { WfcStage::DetectContradiction };
    }

""")
a=text["queue"].index("        let cursor = self.state.choice_cursor.as_mut().expect(\"choice cursor\");")
text["queue"]=text["queue"][:a]+"""        let cursor = self.state.choice_cursor.as_mut().expect("choice cursor");
        let domain = &self.state.domains[node.index()];
        match cursor.phase {
            ChoicePhase::Weigh => {
                for _ in 0..UNIT_PATTERNS {
                    let Some(pattern) = domain.next_set(cursor.pattern) else {
                        if cursor.total > 0.0 {
                            cursor.target = self.state.rng.next_f64() * cursor.total;
                        } else {
                            cursor.uniform = true;
                            cursor.ordinal = self.state.rng.range(u64::from(self.state.domain_counts[node.index()]));
                        }
                        cursor.pattern = 0;
                        cursor.phase = ChoicePhase::Select;
                        return;
                    };
                    cursor.pattern = pattern.index() + 1;
                    cursor.total += self.model.weights().w(pattern);
                }
            }
            ChoicePhase::Select => {
                let mut selected = None;
                for _ in 0..UNIT_PATTERNS {
                    let Some(pattern) = domain.next_set(cursor.pattern) else {
                        let Some(fallback) = cursor.last_positive.or_else(|| domain.first_set()) else {
                            self.state.choice_cursor = None;
                            self.state.contradiction = Some(node);
                            self.state.stage = WfcStage::DetectContradiction;
                            return;
                        };
                        selected = Some(fallback);
                        break;
                    };
                    cursor.pattern = pattern.index() + 1;
                    let hit = if cursor.uniform {
                        let hit = cursor.ordinal == 0;
                        cursor.ordinal = cursor.ordinal.saturating_sub(1);
                        hit
                    } else {
                        let weight = self.model.weights().w(pattern);
                        if weight > 0.0 {
                            cursor.last_positive = Some(pattern);
                            cursor.running += weight;
                        }
                        weight > 0.0 && cursor.running >= cursor.target
                    };
                    if hit {
                        selected = Some(pattern);
                        break;
                    }
                }
                let Some(candidate) = selected else { return };
                cursor.candidate = Some(candidate);
                cursor.pattern = 0;
                cursor.phase = ChoicePhase::Remove;
                self.state.propagation_wave.clear();
                self.state.decisions.push(Decision { node, candidate, trail_mark: self.state.trail.len(), rng_state: self.state.rng.state });
                self.state.tested_tile = Some(candidate);
                self.state.observations += 1;
                self.state.observed.push((node, candidate));
            }
            ChoicePhase::Remove => {
                let candidate = cursor.candidate.expect("selected candidate");
                let mut from = cursor.pattern;
                let mut removed = 0;
                while removed < UNIT_PATTERNS {
                    let Some(pattern) = self.state.domains[node.index()].next_set(from) else { break };
                    from = pattern.index() + 1;
                    if pattern != candidate {
                        self.remove_pattern(node, pattern, true);
                        removed += 1;
                    }
                }
                if self.state.domain_counts[node.index()] > 1 {
                    self.state.choice_cursor.as_mut().expect("choice cursor").pattern = from;
                } else {
                    self.push_entropy(node);
                    self.reset_queue();
                    self.push_queue(node);
                    self.state.choice_cursor = None;
                    self.state.stage = WfcStage::PropagateCompatibilityEdge;
                }
            }
        }
    }

}
//#endregion 🧩️Job
"""

# propagation
between("prop","    fn acquire_source(&mut self) {","    fn wiped_node(&self)","""    fn acquire_source(&mut self) -> bool {
        let Some(source) = self.pop_queue() else {
            self.state.stage = WfcStage::DetectContradiction;
            return false;
        };
        if self.state.propagation_wave.len() < PREVIEW_ITEM_LIMIT {
            self.state.propagation_wave.push(source);
        }
        self.state.arc_cursor = Some(ArcCursor { source, raw_index: 0, raw_bound: self.topology.out_arc_bound(source), target: None });
        true
    }

    /// 🌊️ One unit of constraint propagation: folds the source's candidates into the arc's support, then restricts the target.
    pub(super) fn propagate_one(&mut self) {
        if self.state.contradiction.is_some() {
            self.state.stage = WfcStage::DetectContradiction;
            return;
        }
        if self.state.arc_cursor.is_none() && !self.acquire_source() {
            return;
        }
        let cursor = self.state.arc_cursor.as_mut().expect("arc cursor");
        let source = cursor.source;
        let mut arc = match cursor.target {
            Some(arc) => arc,
            None => {
                if cursor.raw_index == cursor.raw_bound {
                    self.state.arc_cursor = None;
                    return;
                }
                let raw = cursor.raw_index;
                cursor.raw_index += 1;
                let Some((node, relation)) = self.topology.out_arc_at(source, raw) else { return };
                self.state.support.clear();
                self.state.support.resize(self.model.pattern_count().div_ceil(64), 0);
                let source_bits = if self.state.support.is_empty() { 0 } else { self.state.domains[source.index()].word(0) };
                ArcTarget { node, relation, source_word: 0, source_bits, gathered: false, restrict_word: 0, removed: 0, removed_word: 0, changed: false }
            }
        };
        if !arc.gathered {
            self.gather_support(source, &mut arc);
        }
        if arc.gathered && self.restrict_target(&mut arc) {
            self.finish_arc(arc);
            return;
        }
        self.state.arc_cursor.as_mut().expect("arc cursor").target = Some(arc);
    }

    fn gather_support(&mut self, source: NodeId, arc: &mut ArcTarget) {
        let words = self.state.support.len();
        let domain = &self.state.domains[source.index()];
        let mut budget = UNIT_ROW_WORDS;
        loop {
            while arc.source_bits == 0 {
                arc.source_word += 1;
                if arc.source_word >= words {
                    arc.gathered = true;
                    return;
                }
                arc.source_bits = domain.word(arc.source_word);
            }
            if budget < words {
                return;
            }
            budget -= words;
            let pattern = PatternId::from_index(arc.source_word * 64 + arc.source_bits.trailing_zeros() as usize);
            arc.source_bits &= arc.source_bits - 1;
            for (support, &allowed) in self.state.support.iter_mut().zip(self.model.allowed(arc.relation, pattern).words()) {
                *support |= allowed;
            }
        }
    }

    fn restrict_target(&mut self, arc: &mut ArcTarget) -> bool {
        let mut budget = UNIT_PATTERNS;
        loop {
            while arc.removed != 0 {
                if budget == 0 {
                    return false;
                }
                budget -= 1;
                let pattern = PatternId::from_index(arc.removed_word * 64 + arc.removed.trailing_zeros() as usize);
                arc.removed &= arc.removed - 1;
                self.remove_pattern(arc.node, pattern, true);
                arc.changed = true;
            }
            if arc.restrict_word == self.state.support.len() {
                return true;
            }
            arc.removed_word = arc.restrict_word;
            arc.removed = self.state.domains[arc.node.index()].word(arc.restrict_word) & !self.state.support[arc.restrict_word];
            arc.restrict_word += 1;
        }
    }

    fn finish_arc(&mut self, arc: ArcTarget) {
        let target = arc.node;
        self.state.compatibility_edges += 1;
        if arc.changed {
            if self.state.domain_counts[target.index()] == 0 {
                self.state.contradiction = Some(target);
            } else {
                self.push_queue(target);
                self.push_entropy(target);
            }
        }
        self.state.arc_cursor.as_mut().expect("arc cursor").target = None;
    }

""")
between("prop","        if self.state.trail.len() > frame.trail_mark {","        self.state.backtrack_frame = None;\n","""        if self.state.trail.len() > frame.trail_mark {
            for _ in 0..UNIT_PATTERNS.min(self.state.trail.len() - frame.trail_mark) {
                let removed = self.state.trail.pop().expect("trail past frame mark");
                self.add_pattern(removed.node, removed.pattern);
                self.push_entropy(removed.node);
                if self.state.backtrack_path.len() < PREVIEW_ITEM_LIMIT && self.state.backtrack_path.last() != Some(&removed.node) {
                    self.state.backtrack_path.push(removed.node);
                }
                if self.state.trail.last().is_none_or(|next| next.node != removed.node) {
                    break;
                }
            }
            return;
        }
""")
sub("prop","        self.state.revisions[frame.node.index()] += 1;\n","")

sub("restore","    pub(super) revisions: Vec<u64>,\n","")
sub("restore","    pub(super) entropy_heap: BinaryHeap<EntropyEntry>,\n    pub(super) restored","    pub(super) entropy_heap: EntropyQueue,\n    pub(super) restored")
sub("restore","    revisions: Vec<u64>,\n    queued_marks","    queued_marks")
sub("restore","    entropy_heap: BinaryHeap<EntropyEntry>,\n    restored","    entropy_heap: EntropyQueue,\n    restored")
sub("restore","            revisions:self.revisions,\n","")
sub("restore","            revisions: Vec::new(),\n            queued_marks","            queued_marks")
sub("restore","            entropy_heap: BinaryHeap::new(),","            entropy_heap: EntropyQueue::default(),")
sub("restore","self.entropy_heap.push(EntropyEntry { entropy_bits: key.to_bits(), node: NodeId::from_index(self.domain_cursor), revision: 0 });","self.entropy_heap.set(NodeId::from_index(self.domain_cursor), key.to_bits());")
sub("restore","        self.revisions.push(0);\n","")
sub("restore","            revisions: std::mem::take(&mut self.revisions),\n","")
sub("restore","            arc_cursor: None,\n","            arc_cursor: None,\n            support: Vec::new(),\n")
sub("restore","        self.restored = Some(WfcJob {","        let mut fixed = std::mem::take(&mut self.fixed);\n        fixed.sort_by_key(|&(node, _)| node);\n        self.restored = Some(WfcJob {")
sub("restore","            fixed: std::mem::take(&mut self.fixed),\n","            fixed,\n")

sub("rrun","            pop_owner!(self.revisions);\n","")
sub("rrun","            && self.revisions.is_empty()\n","")
sub("run","            pop_owner!(self.state.revisions);\n","")
sub("run","            && self.state.revisions.is_empty()\n","")
sub("run","            pop_owner!(self.state.propagation_wave);\n","            pop_owner!(self.state.support);\n            pop_owner!(self.state.propagation_wave);\n")
sub("run","            && self.state.propagation_wave.is_empty()\n","            && self.state.support.is_empty()\n            && self.state.propagation_wave.is_empty()\n")
sub("mod","    CHECKPOINT_OBSERVED_ENTRY_BYTES","    CHECKPOINT_OBSERVED_ENTRY_BYTES")
sub("mod","use crate::ids::{NodeId, PatternId, RelationId};","use crate::ids::{NodeId, PatternId, RelationId};")
sub("mod","    ensure_materialization_space, put_u32, put_u64, ArcCursor,","    ensure_materialization_space, put_u32, put_u64, ArcCursor, ArcTarget,")

os.makedirs("💼️job/🌡️entropy-queue",exist_ok=True)
open("💼️job/🌡️entropy-queue/🦀️.rs","w").write("""//! 🌡️ Indexed min-heap over the open observed nodes, keyed by heuristic bits then node id. See [`super`].

use super::*;

//#region 🌡️Queue
const ABSENT: u32 = u32::MAX;

/// 🌡️ At most one entry per node, updated in place, so no stale entry is ever popped twice or kept alive.
#[derive(Clone, Debug, Default, semio_framework_value::RetireOwned)]
pub(super) struct EntropyQueue {
    heap: Vec<(u64, NodeId)>,
    slots: Vec<u32>,
}

impl EntropyQueue {
    pub(super) fn set(&mut self, node: NodeId, key: u64) {
        if node.index() >= self.slots.len() {
            self.slots.resize(node.index() + 1, ABSENT);
        }
        let slot = self.slots[node.index()];
        if slot == ABSENT {
            self.heap.push((key, node));
            self.sift_up(self.heap.len() - 1);
        } else {
            let slot = slot as usize;
            let old = std::mem::replace(&mut self.heap[slot].0, key);
            if key < old {
                self.sift_up(slot);
            } else if key > old {
                self.sift_down(slot);
            }
        }
    }

    pub(super) fn remove(&mut self, node: NodeId) {
        let Some(&slot) = self.slots.get(node.index()) else { return };
        if slot != ABSENT {
            self.take(slot as usize);
        }
    }

    pub(super) fn pop(&mut self) -> Option<NodeId> {
        (!self.heap.is_empty()).then(|| self.take(0))
    }

    /// 🧹️ Releases one owned element per call for the incremental close ladder.
    pub(super) fn release_one(&mut self) -> bool {
        self.heap.pop().is_some() || self.slots.pop().is_some()
    }

    pub(super) fn is_empty(&self) -> bool {
        self.heap.is_empty() && self.slots.is_empty()
    }

    fn take(&mut self, slot: usize) -> NodeId {
        let (_, node) = self.heap.swap_remove(slot);
        self.slots[node.index()] = ABSENT;
        if slot < self.heap.len() {
            let moved = self.heap[slot].1;
            self.sift_up(slot);
            self.sift_down(self.slots[moved.index()] as usize);
        }
        node
    }

    fn sift_up(&mut self, mut slot: usize) {
        let entry = self.heap[slot];
        while slot > 0 {
            let parent = (slot - 1) / 2;
            if self.heap[parent] <= entry {
                break;
            }
            self.place(slot, self.heap[parent]);
            slot = parent;
        }
        self.place(slot, entry);
    }

    fn sift_down(&mut self, mut slot: usize) {
        let entry = self.heap[slot];
        loop {
            let mut child = 2 * slot + 1;
            if child >= self.heap.len() {
                break;
            }
            if child + 1 < self.heap.len() && self.heap[child + 1] < self.heap[child] {
                child += 1;
            }
            if entry <= self.heap[child] {
                break;
            }
            self.place(slot, self.heap[child]);
            slot = child;
        }
        self.place(slot, entry);
    }

    fn place(&mut self, slot: usize, entry: (u64, NodeId)) {
        self.heap[slot] = entry;
        self.slots[entry.1.index()] = slot as u32;
    }
}
//#endregion 🌡️Queue
""")
sub("run","if self.state.entropy_heap.pop().is_some() || ","if self.state.entropy_heap.release_one() || ")
sub("rrun","if self.entropy_heap.pop().is_some() || ","if self.entropy_heap.release_one() || ")
for k,v in files.items(): open(v,"w").write(text[k])

queue="💼️job/🌡️entropy-queue/🦀️.rs"
open(queue,"a").write("""
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
""")
open("💼️job/🌡️entropy-queue/🧪️tests/🦀️.rs","w").write("""use serde_json::Value;

use super::*;

#[test]
fn queue_operations_match_the_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).expect("fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let mut queue = EntropyQueue::default();
        for operation in case["operations"].as_array().expect("operations") {
            let node = || NodeId::from_index(operation[1].as_u64().expect("node") as usize);
            match operation[0].as_str().expect("name") {
                "set" => queue.set(node(), operation[2].as_u64().expect("key")),
                "remove" => queue.remove(node()),
                _ => assert_eq!(queue.pop().map(|node| u64::from(node.get())), operation[1].as_u64(), "{}", case["id"]),
            }
        }
        while queue.release_one() {}
        assert!(queue.is_empty());
    }
}
""")
bits=glob.glob("*bitset/🧪️tests/*unit/🦀️.rs")[0]
open(bits,"a").write("""
#[test]
fn next_set_agrees_with_iteration_across_words() {
    let mut set = PatternSet::new_empty(200);
    for index in [0, 1, 63, 64, 127, 130, 199] {
        set.set(PatternId::from_index(index), true);
    }
    for from in 0..=256 {
        assert_eq!(set.next_set(from), set.iter_ones().find(|pattern| pattern.index() >= from), "from {from}");
    }
}
""")
