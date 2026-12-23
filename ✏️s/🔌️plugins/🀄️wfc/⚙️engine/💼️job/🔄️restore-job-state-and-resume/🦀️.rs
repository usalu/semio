//! 🔄️ Restore job state and resume: the run outcome, the restore stage, header and preview and the restore job with its resumption steps. See [`super`].

use super::*;
use semio_framework_value::retirement::RetireOwned;

//#region 🧩️Job
/// 🚦️ What one bounded run of the search loop decided before any outcome is lent.
pub(super) enum WfcRun {
    Yield,
    Cancelled,
    Staged,
}

//#region 🔄️RestoreJob
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value_derive::ToValue)]
pub(super) enum RestoreStage {
    Header,
    Domains,
    Trail,
    Decisions,
    Observed,
    Scope,
    Verify,
    Rebuild,
    Complete,
}

#[derive(Clone, Debug)]
pub(super) struct RestoreHeader {
    pub(super) operation_seed: u64,
    pub(super) preview_sequence: u64,
    pub(super) topology_nodes: usize,
    pub(super) model_fingerprint: u64,
    pub(super) pins_digest: u64,
    pub(super) restrictions_digest: u64,
    pub(super) topology_digest: u64,
    pub(super) terminal: bool,
    pub(super) rng_state: [u64; 4],
    pub(super) observations: u64,
    pub(super) compatibility_edges: u64,
    pub(super) backtracks: u64,
    pub(super) attempt: u32,
    pub(super) attempt_backtracks: u64,
    pub(super) domain_count: usize,
    pub(super) pattern_count: usize,
    pub(super) trail_count: usize,
    pub(super) decision_count: usize,
    pub(super) observed_count: usize,
    pub(super) scoped: bool,
    pub(super) scope_count: usize,
}

#[derive(semio_framework_value_derive::ToValue)]
pub(super) struct RestorePreview {
    pub(super) sequence: u64,
    pub(super) stage: RestoreStage,
    pub(super) completed: usize,
    pub(super) total: usize,
}

/// 🔄️ Fuel-bounded checkpoint decoding and cache/heap reconstruction.
pub struct WfcRestore<T> {
    pub(super) operation: Operation,
    pub(super) model: Option<CompiledModel>,
    pub(super) topology: Option<T>,
    pub(super) config: WfcJobConfig,
    pub(super) initial_domains: Option<Vec<PatternSet>>,
    pub(super) fixed: Vec<(NodeId, PatternId)>,
    pub(super) bytes: Vec<u8>,
    pub(super) cursor: usize,
    pub(super) stage: RestoreStage,
    pub(super) header: Option<RestoreHeader>,
    pub(super) domains: Vec<PatternSet>,
    pub(super) domain_words: Vec<u64>,
    pub(super) trail: Vec<Removal>,
    pub(super) decisions: Vec<Decision>,
    pub(super) observed: Vec<(NodeId, PatternId)>,
    pub(super) scope: Vec<NodeId>,
    pub(super) domain_cursor: usize,
    pattern_cursor: usize,
    pub(super) count: u32,
    pub(super) weight_sum: f64,
    pub(super) weighted_log_sum: f64,
    pub(super) domain_counts: Vec<u32>,
    pub(super) weight_sums: Vec<f64>,
    pub(super) weighted_log_sums: Vec<f64>,
    pub(super) singleton_count: usize,
    pub(super) empty_count: usize,
    pub(super) queued_marks: Vec<u64>,
    pub(super) entropy_heap: EntropyQueue,
    pub(super) restored: Option<WfcJob<T>>,
    pub(super) preview_units: u64,
    pub(super) last_preview_ms: Option<u64>,
    pub(super) publication: Option<Box<Publication>>,
    pub(super) closing: bool,
    pub(super) expected_scoped: Option<bool>,
    pub(super) expected_scope: Vec<NodeId>,
    refusal: Option<WfcRestoreRefusal>,
    pins_digest: u64,
    restrictions_digest: u64,
    sum_tolerances: [f64; 2],
    sums_drifted: bool,
    digest: u64,
    topology_digest: u64,
    arc_cursor: usize,
}

#[doc(hidden)]
#[derive(semio_framework_value::RetireOwned)]
pub struct WfcRestoreStorage<T: RetireOwned> {
    model: Option<CompiledModel>,
    topology: Option<T>,
    initial_domains: Option<Vec<PatternSet>>,
    fixed: Vec<(NodeId, PatternId)>,
    bytes: Vec<u8>,
    domains: Vec<PatternSet>,
    domain_words: Vec<u64>,
    trail: Vec<Removal>,
    decisions: Vec<Decision>,
    observed: Vec<(NodeId, PatternId)>,
    scope: Vec<NodeId>,
    expected_scope: Vec<NodeId>,
    domain_counts: Vec<u32>,
    weight_sums: Vec<f64>,
    weighted_log_sums: Vec<f64>,
    queued_marks: Vec<u64>,
    entropy_heap: EntropyQueue,
    restored: Option<WfcJob<T>>,
}

impl<T: RetireOwned> RetireOwned for WfcRestore<T> {
    type RetirementCursor=<WfcRestoreStorage<T> as RetireOwned>::RetirementCursor;

    fn retirement_ready(&self)->bool {
        self.publication.is_none() && self.restored.as_ref().is_none_or(RetireOwned::retirement_ready)
    }

    fn retirement_seed(self)->Self::RetirementCursor {
        assert!(self.retirement_ready());
        WfcRestoreStorage {
            model:self.model,
            topology:self.topology,
            initial_domains:self.initial_domains,
            fixed:self.fixed,
            bytes:self.bytes,
            domains:self.domains,
            domain_words:self.domain_words,
            trail:self.trail,
            decisions:self.decisions,
            observed:self.observed,
            scope:self.scope,
            expected_scope:self.expected_scope,
            domain_counts:self.domain_counts,
            weight_sums:self.weight_sums,
            weighted_log_sums:self.weighted_log_sums,
            queued_marks:self.queued_marks,
            entropy_heap:self.entropy_heap,
            restored:self.restored,
        }.retirement_seed()
    }

    fn controlled_retirement_supported()->bool {
        semio_framework_value::retirement::support::controlled_retirement_supported::<Self>()
    }

    fn controlled_retirement_supported_in(path:&semio_framework_value::retirement::RetirementSupport<'_>)->bool {
        path.supports::<WfcRestoreStorage<T>>()
    }
}

impl<T: Topology + Clone> WfcRestore<T> {
    pub fn new(operation: Operation, model: CompiledModel, topology: T, config: WfcJobConfig, initial_domains: Option<Vec<PatternSet>>, fixed: Vec<(NodeId, PatternId)>, bytes: Vec<u8>) -> Result<Self, String> {
        if bytes.is_empty() {
            return Err(WFC_CHECKPOINT_STATE_ABSENT.into());
        }
        if bytes.len() > MAX_CHECKPOINT_BYTES {
            return Err("wfc-checkpoint-admission-exceeded".into());
        }
        let pins_digest = pins_digest(topology.node_count(), &fixed);
        let sum_tolerances = (0..model.pattern_count()).map(PatternId::from_index).fold([1e-6, 1e-6], |[sum, log], pattern| [sum + 1e-6 * model.weights().w(pattern).abs(), log + 1e-6 * model.weights().w_ln_w(pattern).abs()]);
        Ok(Self {
            operation,
            model: Some(model),
            topology: Some(topology),
            config,
            initial_domains,
            fixed,
            bytes,
            cursor: 0,
            stage: RestoreStage::Header,
            header: None,
            domains: Vec::new(),
            domain_words: Vec::new(),
            trail: Vec::new(),
            decisions: Vec::new(),
            observed: Vec::new(),
            scope: Vec::new(),
            domain_cursor: 0,
            pattern_cursor: 0,
            count: 0,
            weight_sum: 0.0,
            weighted_log_sum: 0.0,
            domain_counts: Vec::new(),
            weight_sums: Vec::new(),
            weighted_log_sums: Vec::new(),
            singleton_count: 0,
            empty_count: 0,
            queued_marks: Vec::new(),
            entropy_heap: EntropyQueue::default(),
            restored: None,
            preview_units: 0,
            last_preview_ms: None,
            publication: None,
            closing: false,
            expected_scoped: None,
            expected_scope: Vec::new(),
            refusal: None,
            pins_digest,
            restrictions_digest: INPUT_DIGEST_SEED,
            sum_tolerances,
            sums_drifted: false,
            digest: INPUT_DIGEST_SEED,
            topology_digest: INPUT_DIGEST_SEED,
            arc_cursor: 0,
        })
    }

    /// 🎯️ States the scope this job solves, so that a checkpoint of any other scope is refused; without it the checkpoint's scope is carried. Set it before the first step.
    pub fn with_scope(mut self, scope: Option<Vec<NodeId>>) -> Self {
        let node_count = self.topology.as_ref().map_or(0, |topology| topology.node_count());
        self.expected_scoped = Some(scope.is_some());
        self.expected_scope = scope.unwrap_or_default();
        self.expected_scope.retain(|node| node.index() < node_count);
        self.expected_scope.sort_unstable();
        self.expected_scope.dedup();
        self
    }

    /// 🚪️ Why this restore refused its checkpoint; `None` while it runs and for a malformed checkpoint.
    pub fn refusal(&self) -> Option<WfcRestoreRefusal> {
        self.refusal
    }

    fn refuse(&mut self, refusal: WfcRestoreRefusal) -> String {
        self.refusal = Some(refusal);
        refusal.code().into()
    }

    pub(super) fn take(&mut self, count: usize) -> Result<&[u8], String> {
        let end = self.cursor.checked_add(count).ok_or("wfc-checkpoint-overflow")?;
        let value = self.bytes.get(self.cursor..end).ok_or("wfc-checkpoint-truncated")?;
        self.cursor = end;
        self.digest = fold_checkpoint(self.digest, value);
        Ok(value)
    }

    pub(super) fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take(size_of::<u32>())?.try_into().map_err(|_| "wfc-checkpoint-truncated")?))
    }

    pub(super) fn u64(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.take(size_of::<u64>())?.try_into().map_err(|_| "wfc-checkpoint-truncated")?))
    }

    fn decode_header(&mut self) -> Result<(), String> {
        if self.take(CHECKPOINT_MAGIC.len())? != CHECKPOINT_MAGIC {
            return Err("wfc-checkpoint-version-mismatch".into());
        }
        let operation_seed = self.u64()?;
        let preview_sequence = self.u64()?;
        let topology_nodes = usize::try_from(self.u64()?).map_err(|_| "wfc-checkpoint-capacity")?;
        let model_fingerprint = self.u64()?;
        let pins_digest = self.u64()?;
        let restrictions_digest = self.u64()?;
        let topology_digest = self.u64()?;
        if self.u64()? != config_digest(&self.config) {
            return Err(self.refuse(WfcRestoreRefusal::Input));
        }
        let terminal = match self.u64()? {
            0 => false,
            1 => true,
            _ => return Err("wfc-checkpoint-terminal-invalid".into()),
        };
        let mut rng_state = [0; 4];
        for word in &mut rng_state {
            *word = self.u64()?;
        }
        let observations = self.u64()?;
        let compatibility_edges = self.u64()?;
        let backtracks = self.u64()?;
        let attempt = u32::try_from(self.u64()?).map_err(|_| "wfc-checkpoint-attempt-out-of-range")?;
        let attempt_backtracks = self.u64()?;
        let domain_count = usize::try_from(self.u64()?).map_err(|_| "wfc-checkpoint-capacity")?;
        let pattern_count = usize::try_from(self.u64()?).map_err(|_| "wfc-checkpoint-capacity")?;
        let trail_count = usize::try_from(self.u64()?).map_err(|_| "wfc-checkpoint-capacity")?;
        let decision_count = usize::try_from(self.u64()?).map_err(|_| "wfc-checkpoint-capacity")?;
        let observed_count = usize::try_from(self.u64()?).map_err(|_| "wfc-checkpoint-capacity")?;
        let scope_field = usize::try_from(self.u64()?).map_err(|_| "wfc-checkpoint-capacity")?;
        let (scoped, scope_count) = (scope_field != 0, scope_field.saturating_sub(1));
        if self.cursor != CHECKPOINT_FIXED_HEADER_BYTES {
            return Err("wfc-checkpoint-header-size-mismatch".into());
        }
        let expected_bytes = CheckpointCounts { domain_count, pattern_count, trail_count, decision_count, observed_count, scope_count }.checked_bytes().ok_or("wfc-checkpoint-capacity")?;
        let model = self.model.as_ref().ok_or("wfc-checkpoint-restore-consumed")?;
        let topology = self.topology.as_ref().ok_or("wfc-checkpoint-restore-consumed")?;
        if operation_seed != self.operation.seed
            || model_fingerprint != model.fingerprint()
            || topology_nodes != topology.node_count()
            || domain_count != topology_nodes
            || pattern_count != model.pattern_count()
            || observed_count as u64 != observations
            || scope_count > domain_count
            || expected_bytes != self.bytes.len()
            || attempt >= self.config.max_attempts.max(1)
        {
            return Err(self.refuse(WfcRestoreRefusal::Input));
        }
        if pins_digest != self.pins_digest {
            return Err(self.refuse(WfcRestoreRefusal::Pins));
        }
        if self.expected_scoped.is_some_and(|expected| expected != scoped || self.expected_scope.len() != scope_count) {
            return Err(self.refuse(WfcRestoreRefusal::Scope));
        }
        if self.initial_domains.as_ref().is_some_and(|domains| domains.len() != domain_count) {
            return Err(self.refuse(WfcRestoreRefusal::Restrictions));
        }
        self.operation.preview_sequence = preview_sequence;
        self.header = Some(RestoreHeader {
            operation_seed,
            preview_sequence,
            topology_nodes,
            model_fingerprint,
            pins_digest,
            restrictions_digest,
            topology_digest,
            terminal,
            rng_state,
            observations,
            compatibility_edges,
            backtracks,
            attempt,
            attempt_backtracks,
            domain_count,
            pattern_count,
            trail_count,
            decision_count,
            observed_count,
            scoped,
            scope_count,
        });
        self.stage = RestoreStage::Domains;
        Ok(())
    }

    pub(super) fn decode_one(&mut self) -> Result<(), String> {
        if self.stage == RestoreStage::Header {
            return self.decode_header();
        }
        let header = self.header.as_ref().ok_or("wfc-checkpoint-header-missing")?.clone();
        match self.stage {
            RestoreStage::Header => return self.decode_header(),
            RestoreStage::Domains => {
                if self.domains.len() == header.domain_count {
                    self.stage = RestoreStage::Trail;
                } else if self.domain_words.len() == header.pattern_count.div_ceil(64) + 2 {
                    let mut words = std::mem::take(&mut self.domain_words);
                    let weighted_log_sum = f64::from_bits(words.pop().ok_or("wfc-checkpoint-domain-invalid")?);
                    let weight_sum = f64::from_bits(words.pop().ok_or("wfc-checkpoint-domain-invalid")?);
                    if !weight_sum.is_finite() || !weighted_log_sum.is_finite() {
                        return Err("wfc-checkpoint-domain-invalid".into());
                    }
                    self.weight_sums.push(weight_sum);
                    self.weighted_log_sums.push(weighted_log_sum);
                    self.domains.push(PatternSet::from_words(header.pattern_count, words).ok_or("wfc-checkpoint-domain-invalid")?);
                } else {
                    let word = self.u64()?;
                    self.domain_words.push(word);
                }
            }
            RestoreStage::Trail => {
                if self.trail.len() == header.trail_count {
                    self.stage = RestoreStage::Decisions;
                } else {
                    let node = NodeId(self.u32()?);
                    let pattern = PatternId(self.u32()?);
                    if node.index() >= header.domain_count || pattern.index() >= header.pattern_count {
                        return Err("wfc-checkpoint-trail-out-of-range".into());
                    }
                    self.trail.push(Removal { node, pattern });
                }
            }
            RestoreStage::Decisions => {
                if self.decisions.len() == header.decision_count {
                    self.stage = RestoreStage::Observed;
                } else {
                    let node = NodeId(self.u32()?);
                    let candidate = PatternId(self.u32()?);
                    let trail_mark = usize::try_from(self.u64()?).map_err(|_| "wfc-checkpoint-capacity")?;
                    let mut rng_state = [0; 4];
                    for word in &mut rng_state {
                        *word = self.u64()?;
                    }
                    if node.index() >= header.domain_count || candidate.index() >= header.pattern_count || trail_mark > header.trail_count {
                        return Err("wfc-checkpoint-decision-out-of-range".into());
                    }
                    self.decisions.push(Decision { node, candidate, trail_mark, rng_state });
                }
            }
            RestoreStage::Observed => {
                if self.observed.len() == header.observed_count {
                    self.stage = RestoreStage::Scope;
                } else {
                    let node = NodeId(self.u32()?);
                    let pattern = PatternId(self.u32()?);
                    if node.index() >= header.domain_count || pattern.index() >= header.pattern_count {
                        return Err("wfc-checkpoint-observation-out-of-range".into());
                    }
                    self.observed.push((node, pattern));
                }
            }
            RestoreStage::Scope => {
                if self.scope.len() == header.scope_count {
                    self.stage = RestoreStage::Verify;
                } else {
                    let node = NodeId(self.u32()?);
                    if node.index() >= header.domain_count || self.scope.last().is_some_and(|last| *last >= node) {
                        return Err("wfc-checkpoint-scope-invalid".into());
                    }
                    if self.expected_scoped.is_some() && self.expected_scope.get(self.scope.len()) != Some(&node) {
                        return Err(self.refuse(WfcRestoreRefusal::Scope));
                    }
                    self.scope.push(node);
                }
            }
            RestoreStage::Verify => {
                let digest = self.digest;
                if self.u64()? != digest {
                    return Err(WFC_CHECKPOINT_DAMAGED.into());
                }
                if self.cursor != self.bytes.len() {
                    return Err("wfc-checkpoint-trailing-bytes".into());
                }
                self.stage = RestoreStage::Rebuild;
            }
            RestoreStage::Rebuild => self.rebuild_one()?,
            RestoreStage::Complete => self.finish()?,
        }
        Ok(())
    }

    fn rebuild_one(&mut self) -> Result<(), String> {
        let header = self.header.as_ref().ok_or("wfc-checkpoint-header-missing")?.clone();
        if self.domain_cursor == header.domain_count {
            let decided = if header.scoped { self.scope.iter().all(|node| self.domain_counts[node.index()] == 1) } else { self.singleton_count == header.domain_count };
            if header.terminal && !decided {
                return Err("wfc-checkpoint-terminal-incomplete".into());
            }
            if self.sums_drifted {
                return Err("wfc-checkpoint-domain-invalid".into());
            }
            if self.topology_digest != header.topology_digest {
                return Err(self.refuse(WfcRestoreRefusal::Input));
            }
            if self.restrictions_digest != header.restrictions_digest {
                return Err(self.refuse(WfcRestoreRefusal::Restrictions));
            }
            self.stage = RestoreStage::Complete;
            return Ok(());
        }
        if self.pattern_cursor < header.pattern_count {
            let pattern = PatternId::from_index(self.pattern_cursor);
            self.pattern_cursor += 1;
            if self.domains[self.domain_cursor].get(pattern) {
                let weights = self.model.as_ref().ok_or("wfc-checkpoint-restore-consumed")?.weights();
                self.count += 1;
                self.weight_sum += weights.w(pattern);
                self.weighted_log_sum += weights.w_ln_w(pattern);
            }
            return Ok(());
        }
        let topology = self.topology.as_ref().ok_or("wfc-checkpoint-restore-consumed")?;
        if !fold_arcs(topology, NodeId::from_index(self.domain_cursor), &mut self.arc_cursor, &mut self.topology_digest) {
            return Ok(());
        }
        let restrictions_digest = match &self.initial_domains {
            Some(initial) => initial.get(self.domain_cursor).filter(|domain| domain.len() == header.pattern_count).map(|domain| (0..domain.word_count()).fold(self.restrictions_digest, |digest, word| fold_input_digest(digest, domain.word(word)))),
            None => Some((0..header.pattern_count.div_ceil(64)).fold(self.restrictions_digest, |digest, word| fold_input_digest(digest, full_domain_word(header.pattern_count, word)))),
        };
        let Some(restrictions_digest) = restrictions_digest else {
            return Err(self.refuse(WfcRestoreRefusal::Restrictions));
        };
        self.restrictions_digest = restrictions_digest;
        let (weight_sum, weighted_log_sum) = (self.weight_sums[self.domain_cursor], self.weighted_log_sums[self.domain_cursor]);
        self.sums_drifted |= (weight_sum - self.weight_sum).abs() > self.sum_tolerances[0] || (weighted_log_sum - self.weighted_log_sum).abs() > self.sum_tolerances[1];
        self.domain_counts.push(self.count);
        self.singleton_count += usize::from(self.count == 1);
        self.empty_count += usize::from(self.count == 0);
        if self.count > 1 && (!header.scoped || self.scope.binary_search(&NodeId::from_index(self.domain_cursor)).is_ok()) {
            let key = heuristics::key(self.config.heuristic, self.count, heuristics::shannon_entropy(weight_sum, weighted_log_sum));
            self.entropy_heap.set(NodeId::from_index(self.domain_cursor), key.to_bits());
        }
        self.queued_marks.push(0);
        self.domain_cursor += 1;
        self.pattern_cursor = 0;
        self.arc_cursor = 0;
        self.count = 0;
        self.weight_sum = 0.0;
        self.weighted_log_sum = 0.0;
        Ok(())
    }

    pub(super) fn finish(&mut self) -> Result<(), String> {
        let header = self.header.take().ok_or("wfc-checkpoint-header-missing")?;
        let (model, topology) = self.model.take().zip(self.topology.take()).ok_or("wfc-checkpoint-restore-consumed")?;
        let mut state = WfcState {
            operation_seed: header.operation_seed,
            preview_sequence: header.preview_sequence,
            topology_nodes: header.topology_nodes,
            model_fingerprint: header.model_fingerprint,
            stage: if header.terminal { WfcStage::Complete } else { WfcStage::FindMinimumEntropySlot },
            domains: std::mem::take(&mut self.domains),
            domain_counts: std::mem::take(&mut self.domain_counts),
            domain_weight_sums: std::mem::take(&mut self.weight_sums),
            domain_weighted_log_sums: std::mem::take(&mut self.weighted_log_sums),
            singleton_count: self.singleton_count,
            empty_count: self.empty_count,
            init_node: header.domain_count,
            init_cursor: InitCursor::default(),
            queue: VecDeque::new(),
            queued_marks: std::mem::take(&mut self.queued_marks),
            queue_epoch: 1,
            arc_cursor: None,
            support: Vec::new(),
            choice_cursor: None,
            trail: std::mem::take(&mut self.trail),
            decisions: std::mem::take(&mut self.decisions),
            backtrack_frame: None,
            entropy_heap: std::mem::take(&mut self.entropy_heap),
            rng: JobRng { state: header.rng_state },
            active_slot: None,
            tested_tile: None,
            contradiction: None,
            propagation_wave: Vec::with_capacity(PREVIEW_ITEM_LIMIT),
            backtrack_path: Vec::with_capacity(PREVIEW_ITEM_LIMIT),
            observations: header.observations,
            compatibility_edges: header.compatibility_edges,
            backtracks: header.backtracks,
            attempt: header.attempt,
            attempt_backtracks: header.attempt_backtracks,
            restarting: false,
            failure: None,
            observed: std::mem::take(&mut self.observed),
            scoped: false,
            scope: Vec::new(),
            unreported: Vec::with_capacity(header.topology_nodes),
            unreported_marks: vec![0; header.topology_nodes.div_ceil(64)],
            scope_marks: Vec::new(),
            scope_open: 0,
            pins_digest: header.pins_digest,
            restrictions_digest: header.restrictions_digest,
            topology_digest: header.topology_digest,
        };
        if header.scoped {
            state.assign_scope(std::mem::take(&mut self.scope));
        }
        let mut fixed = std::mem::take(&mut self.fixed);
        fixed.sort_by_key(|&(node, _)| node);
        self.restored = Some(WfcJob {
            operation: self.operation,
            model,
            topology,
            config: self.config,
            initial_domains: self.initial_domains.take(),
            fixed,
            state,
            checkpoint_build: None,
            final_checkpoint: None,
            commit_build: None,
            completed_commit: None,
            preview_units: 0,
            last_preview_ms: None,
            publication: None,
            publish_intermediate: true,
            closing: false,
            visible: Vec::new(),
        });
        Ok(())
    }

    pub fn take_job(&mut self) -> Option<WfcJob<T>> {
        self.restored.take()
    }

    pub(super) fn progress(&self) -> (usize, usize) {
        let Some(header) = &self.header else {
            return (0, 1);
        };
        match self.stage {
            RestoreStage::Header => (0, 1),
            RestoreStage::Domains => (self.domains.len(), header.domain_count),
            RestoreStage::Trail => (self.trail.len(), header.trail_count),
            RestoreStage::Decisions => (self.decisions.len(), header.decision_count),
            RestoreStage::Observed => (self.observed.len(), header.observed_count),
            RestoreStage::Scope => (self.scope.len(), header.scope_count),
            RestoreStage::Verify => (0, 1),
            RestoreStage::Rebuild => (self.domain_cursor, header.domain_count),
            RestoreStage::Complete => (1, 1),
        }
    }
}
//#endregion 🔄️RestoreJob
//#endregion 🧩️Job
