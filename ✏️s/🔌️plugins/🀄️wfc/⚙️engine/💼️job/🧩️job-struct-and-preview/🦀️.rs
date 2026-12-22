//! 🧩️ Job struct and preview: the WFC job, its construction from a model or a checkpoint, the preview, the commit and the single step advance. See [`super`].

use super::*;
use semio_framework_value::retirement::RetireOwned;

//#region 🧩️Job
pub struct WfcJob<T> {
    pub(super) operation: Operation,
    pub(super) model: CompiledModel,
    pub(super) topology: T,
    pub(super) config: WfcJobConfig,
    pub(super) initial_domains: Option<Vec<PatternSet>>,
    pub(super) fixed: Vec<(NodeId, PatternId)>,
    pub(super) state: WfcState,
    pub(super) checkpoint_build: Option<CheckpointBuild>,
    pub(super) final_checkpoint: Option<Vec<u8>>,
    pub(super) commit_build: Option<CommitBuild>,
    pub(super) completed_commit: Option<WfcCommit>,
    pub(super) preview_units: u64,
    pub(super) last_preview_ms: Option<u64>,
    pub(super) publication: Option<Box<Publication>>,
    pub(super) publish_intermediate: bool,
    pub(super) closing: bool,
    pub(super) visible: Vec<VisibleCell>,
}

#[doc(hidden)]
#[derive(semio_framework_value::RetireOwned)]
pub struct WfcJobStorage<T: RetireOwned> {
    model: CompiledModel,
    topology: T,
    initial_domains: Option<Vec<PatternSet>>,
    fixed: Vec<(NodeId, PatternId)>,
    state: WfcState,
    checkpoint_build: Option<CheckpointBuild>,
    final_checkpoint: Option<Vec<u8>>,
    commit_build: Option<CommitBuild>,
    completed_commit: Option<WfcCommit>,
    visible: Vec<VisibleCell>,
}

impl<T: RetireOwned> RetireOwned for WfcJob<T> {
    type RetirementCursor=<WfcJobStorage<T> as RetireOwned>::RetirementCursor;

    fn retirement_ready(&self)->bool {
        self.publication.is_none()
    }

    fn retirement_seed(self)->Self::RetirementCursor {
        assert!(self.retirement_ready());
        WfcJobStorage {
            model:self.model,
            topology:self.topology,
            initial_domains:self.initial_domains,
            fixed:self.fixed,
            state:self.state,
            checkpoint_build:self.checkpoint_build,
            final_checkpoint:self.final_checkpoint,
            commit_build:self.commit_build,
            completed_commit:self.completed_commit,
            visible:self.visible,
        }.retirement_seed()
    }

    fn controlled_retirement_supported()->bool {
        semio_framework_value::retirement::support::controlled_retirement_supported::<Self>()
    }

    fn controlled_retirement_supported_in(path:&semio_framework_value::retirement::RetirementSupport<'_>)->bool {
        path.supports::<WfcJobStorage<T>>()
    }
}

impl<T: Topology + Clone> WfcJob<T> {
    pub fn new(operation: Operation, model: CompiledModel, topology: T, config: WfcJobConfig, initial_domains: Option<Vec<PatternSet>>, fixed: Vec<(NodeId, PatternId)>) -> Self {
        let node_count = topology.node_count();
        assert!(initial_domains.as_ref().is_none_or(|domains| domains.len() == node_count));
        let state = WfcState {
            operation_id: operation.operation.0,
            base_revision: operation.base_revision.0,
            generation: operation.generation.0,
            operation_seed: operation.seed,
            preview_sequence: operation.preview_sequence,
            topology_nodes: node_count,
            model_fingerprint: model.fingerprint(),
            stage: WfcStage::InitializeDomains,
            domains: Vec::new(),
            domain_counts: Vec::new(),
            domain_weight_sums: Vec::new(),
            domain_weighted_log_sums: Vec::new(),
            singleton_count: 0,
            empty_count: 0,
            revisions: Vec::new(),
            init_node: 0,
            init_cursor: InitCursor::default(),
            queue: VecDeque::new(),
            queued_marks: Vec::new(),
            queue_epoch: 1,
            arc_cursor: None,
            choice_cursor: None,
            trail: Vec::new(),
            decisions: Vec::new(),
            backtrack_frame: None,
            entropy_heap: BinaryHeap::new(),
            rng: JobRng::from_seed(operation.seed),
            active_slot: None,
            tested_tile: None,
            contradiction: None,
            propagation_wave: Vec::with_capacity(PREVIEW_ITEM_LIMIT),
            changed_domains: Vec::with_capacity(PREVIEW_ITEM_LIMIT),
            backtrack_path: Vec::with_capacity(PREVIEW_ITEM_LIMIT),
            observations: 0,
            compatibility_edges: 0,
            backtracks: 0,
            observed: Vec::new(),
            attempt: 0,
            attempt_backtracks: 0,
            restarting: false,
            failure: None,
            scoped: false,
            scope: Vec::new(),
            scope_marks: Vec::new(),
            scope_open: 0,
        };
        Self { operation, model, topology, config, initial_domains, fixed, state, checkpoint_build: None, final_checkpoint: None, commit_build: None, completed_commit: None, preview_units: 0, last_preview_ms: None, publication: None, publish_intermediate: true, closing: false, visible: Vec::new() }
    }

    /// 🏁️ Drives the same collapse and terminal commit for a caller that consumes only the verdict.
    pub fn with_terminal_publications(mut self) -> Self {
        self.publish_intermediate = false;
        self
    }

    /// 🎯️ Observes only these nodes and completes once all of them are decided, propagation is quiescent and no domain is empty. `Some(vec![])` only propagates, `None` solves everything. Ids outside the topology are ignored. Set it before the first step; a restored job carries the scope of its checkpoint.
    pub fn with_scope(mut self, scope: Option<Vec<NodeId>>) -> Self {
        let node_count = self.state.topology_nodes;
        let scope = scope.map(|mut nodes| {
            nodes.retain(|node| node.index() < node_count);
            nodes.sort_unstable();
            nodes.dedup();
            nodes
        });
        if self.state.stage != WfcStage::InitializeDomains || self.state.init_node != 0 {
            assert!(self.scope() == scope.as_deref(), "the scope of a started WFC job cannot change");
            return self;
        }
        match scope {
            Some(nodes) => self.state.assign_scope(nodes),
            None => {
                self.state.scoped = false;
                self.state.scope = Vec::new();
                self.state.scope_marks = Vec::new();
                self.state.scope_open = 0;
            }
        }
        self
    }

    /// 🎯️ The observed nodes in ascending order, `None` for an unscoped job.
    pub fn scope(&self) -> Option<&[NodeId]> {
        self.state.scoped.then_some(self.state.scope.as_slice())
    }

    /// 🔢️ Remaining candidates per node; shorter than the topology while domains are still initializing.
    pub fn domain_counts(&self) -> &[u32] {
        &self.state.domain_counts
    }

    /// 🎭️ The candidates of one node, `None` outside the topology or before the node is initialized.
    pub fn domain(&self, node: NodeId) -> Option<&PatternSet> {
        self.state.domains.get(node.index())
    }

    /// 🌡️ Weighted Shannon entropy of one node in nats: `0` once decided, `None` for an empty or uninitialized domain.
    pub fn entropy(&self, node: NodeId) -> Option<f64> {
        let index = node.index();
        match *self.state.domain_counts.get(index)? {
            0 => None,
            1 => Some(0.0),
            _ => Some(heuristics::shannon_entropy(self.state.domain_weight_sums[index], self.state.domain_weighted_log_sums[index]).max(0.0)),
        }
    }

    /// 🌊️ The cells the search is touching, without cloning.
    pub fn activity(&self) -> WfcActivity<'_> {
        WfcActivity { active: self.state.active_slot, wave: &self.state.propagation_wave, contradiction: self.state.contradiction, backtrack: &self.state.backtrack_path }
    }

    /// 🧩️ One entry per node: the pattern of every decided node, `None` for open ones; all `None` after a failed run. It is the result of a scoped run once the job reports [`SearchPulse::Solved`].
    pub fn partial_assignment(&self) -> Vec<Option<u32>> {
        let failed = self.failure().is_some();
        (0..self.state.topology_nodes)
            .map(|index| (!failed && self.state.domain_counts.get(index) == Some(&1)).then(|| self.state.domains[index].first_set().map(PatternId::get)).flatten())
            .collect()
    }

    pub fn from_checkpoint(operation: Operation, model: CompiledModel, topology: T, config: WfcJobConfig, initial_domains: Option<Vec<PatternSet>>, fixed: Vec<(NodeId, PatternId)>, bytes: &[u8], now_us:fn()->Option<u64>, site:HeadlessSite) -> Result<Self, HeadlessFailure<WfcRestore<T>,Self>>
    where T: Send + 'static {
        let restore=WfcRestore::new(operation,model,topology,config,initial_domains,fixed,bytes.to_vec()).map_err(HeadlessFailure::rejected)?;
        run_headless(restore,operation,now_us,site,|restore,_|restore.take_job().ok_or_else(||"wfc-restore-completed-without-job".to_string()))
    }

    pub fn preview(&self, sequence: u64) -> WfcPreview {
        let mut remaining = PREVIEW_ITEM_LIMIT;
        let mut candidates = Vec::new();
        if let Some(domain) = self.state.active_slot.and_then(|node| self.state.domains.get(node.index())) {
            for index in 0..self.model.pattern_count() {
                if remaining == 0 {
                    break;
                }
                remaining -= 1;
                let pattern = PatternId::from_index(index);
                if domain.get(pattern) {
                    candidates.push(pattern.get());
                }
            }
        }
        let mut changed_domains = Vec::new();
        for &node in self.state.changed_domains.iter().take(PREVIEW_ITEM_LIMIT) {
            if remaining == 0 {
                break;
            }
            let mut patterns = Vec::new();
            for index in 0..self.model.pattern_count() {
                if remaining == 0 {
                    break;
                }
                remaining -= 1;
                let pattern = PatternId::from_index(index);
                if self.state.domains[node.index()].get(pattern) {
                    patterns.push(pattern.get());
                }
            }
            changed_domains.push((node.get(), patterns));
        }
        let incomplete_grid = self
            .state
            .domains
            .iter()
            .zip(self.state.domain_counts.iter())
            .take(PREVIEW_ITEM_LIMIT)
            .map(|(domain, &count)| {
                if count != 1 {
                    return None;
                }
                for index in 0..self.model.pattern_count() {
                    if remaining == 0 {
                        return None;
                    }
                    remaining -= 1;
                    let pattern = PatternId::from_index(index);
                    if domain.get(pattern) {
                        return Some(pattern.get());
                    }
                }
                None
            })
            .collect();
        let truncated = self.state.domains.len() > PREVIEW_ITEM_LIMIT
            || self.model.pattern_count() > PREVIEW_ITEM_LIMIT
            || self.state.propagation_wave.len() == PREVIEW_ITEM_LIMIT
            || self.state.changed_domains.len() == PREVIEW_ITEM_LIMIT
            || self.state.backtrack_path.len() == PREVIEW_ITEM_LIMIT
            || remaining == 0;
        WfcPreview {
            sequence,
            stage: self.state.stage,
            active_slot: self.state.active_slot.map(NodeId::get),
            candidates,
            tested_tile: self.state.tested_tile.map(PatternId::get),
            propagation_wave: self.state.propagation_wave.iter().copied().map(NodeId::get).collect(),
            changed_domains,
            contradiction: self.state.contradiction.map(NodeId::get),
            backtrack_path: self.state.backtrack_path.iter().copied().map(NodeId::get).collect(),
            incomplete_grid,
            domain_count: self.state.domains.len(),
            truncated,
            observations: self.state.observations,
            compatibility_edges: self.state.compatibility_edges,
            backtracks: self.state.backtracks,
        }
    }

    pub fn commit(&self) -> Option<WfcCommit> {
        (self.state.stage == WfcStage::Complete && self.terminal_pulse() == SearchPulse::Solved && self.state.singleton_count == self.state.domains.len()).then(|| WfcCommit {
            assignment: self.state.domains.iter().map(|domain| domain.first_set().expect("complete WFC domain").get()).collect(),
            observations: self.state.observations,
            compatibility_edges: self.state.compatibility_edges,
            backtracks: self.state.backtracks,
        })
    }

    pub fn domain_masks(&self) -> Vec<PatternSet> {
        self.state.domains.clone()
    }

    /// 👁 Writes one pattern id per node. `u32::MAX` means the domain is not a singleton.
    pub fn write_singleton_patterns(&self, into: &mut Vec<u32>) {
        into.clear();
        into.reserve(self.state.domain_counts.len());
        for (index, domain) in self.state.domains.iter().enumerate() {
            let pattern = if self.state.domain_counts[index] == 1 { domain.first_set().map(|pattern| pattern.get()).unwrap_or(u32::MAX) } else { u32::MAX };
            into.push(pattern);
        }
    }

    pub fn metrics(&self) -> (u64, u64, u64) {
        (self.state.observations, self.state.compatibility_edges, self.state.backtracks)
    }

    pub fn observed(&self) -> &[(NodeId, PatternId)] {
        &self.state.observed
    }

    /// 👁️ One solver unit with no payload admission, so a fill run can drain headlessly and
    /// publish a single trace of the collapses and discards that happened in the burst.
    pub fn advance_one(&mut self) -> SearchPulse {
        if self.state.stage == WfcStage::Complete {
            return self.terminal_pulse();
        }
        let observations = self.state.observations;
        let backtracks = self.state.backtracks;
        let observed_len = self.state.observed.len();
        match self.state.stage {
            WfcStage::InitializeDomains => self.initialize_one(),
            WfcStage::FindMinimumEntropySlot => self.find_slot(),
            WfcStage::ChooseCandidate => self.choose_one(),
            WfcStage::PropagateCompatibilityEdge => self.propagate_one(),
            WfcStage::DetectContradiction => self.detect(),
            WfcStage::BacktrackTrailEntry => self.backtrack_one(),
            WfcStage::CommitSlot => self.state.stage = WfcStage::FindMinimumEntropySlot,
            WfcStage::MaterializeCheckpoint | WfcStage::MaterializeCommit | WfcStage::Complete => {}
        }
        if self.state.observations > observations {
            if let Some((node, pattern)) = self.state.observed.get(observed_len) {
                return SearchPulse::Collapsed { node: node.get(), pattern: pattern.get() };
            }
        }
        if self.state.backtracks > backtracks {
            if let Some(frame) = self.state.backtrack_frame {
                return SearchPulse::Discarded { node: frame.node.get(), pattern: frame.candidate.get() };
            }
        }
        if self.state.stage == WfcStage::Complete {
            return self.terminal_pulse();
        }
        SearchPulse::Worked
    }

    fn terminal_pulse(&self) -> SearchPulse {
        if self.state.contradiction.is_some() || self.state.empty_count > 0 || !self.state.goal_reached() {
            SearchPulse::Unsatisfiable
        } else {
            SearchPulse::Solved
        }
    }

}
//#endregion 🧩️Job
