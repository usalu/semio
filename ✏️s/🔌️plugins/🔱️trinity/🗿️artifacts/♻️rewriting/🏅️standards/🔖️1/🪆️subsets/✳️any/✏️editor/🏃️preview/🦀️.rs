//! 🏃️ The live preview: what it was asked for, the budgeted session that answers it and the result render and commands read.
//! Local to one editor instance, never persisted and never part of history.

use std::borrow::Cow;
use std::fmt;
use std::sync::Arc;
use std::task::Poll;

use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot;
use semio_s_artifact_trinity_rewriting_layout::standards::v1::subsets::any::schema::layout::RuleLayout;
use semio_s_artifact_trinity_rewriting_inferences::{compile_placed_rule, effective_bindings, Rule};
use semio_s_trinity_port_graph_rewriting as engine;
use semio_s_trinity_port_graph_rewriting::{Diagnostic, Explanation, Match, MatchSearch, Outcome, PortGraph, Progress, Properties, Rewrite, SharedStep};
#[cfg(test)]
use semio_s_trinity_port_graph_rewriting::Step;

#[path = "🏠️owner/🦀️.rs"]
pub mod owner;
#[path = "⏯️run/🦀️.rs"]
pub mod run;
#[path = "🧵️job/🦀️.rs"]
pub mod job;
#[path = "🕸️working-graph/🦀️.rs"]
pub mod working_graph;
use working_graph::{engine_edge, engine_node};

/// 🎯️ Everything one preview is computed from.
#[derive(Clone, Debug)]
pub struct PreviewRequest {
    pub rule: Rule,
    pub layout: RuleLayout,
    pub bindings: Properties,
    pub selected: Option<Match>,
    pub graph: Arc<SemioGraphSnapshot>,
    pub digest: u64,
}

struct Fingerprint(u64);

impl Fingerprint {
    fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    fn of(args: fmt::Arguments<'_>) -> u64 {
        let mut digest = Self::new();
        fmt::write(&mut digest, args).expect("preview fingerprint writer cannot fail");
        digest.0
    }
}

impl fmt::Write for Fingerprint {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for byte in text.bytes() {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
        Ok(())
    }
}

/// 🔑️ A fingerprint of a request's inputs; `graph_identity` changes whenever the working graph does.
pub fn request_digest(rule: &Rule, bindings: &Properties, selected: Option<&Match>, graph_identity: owner::GraphIdentity, epoch: u32) -> u64 {
    Fingerprint::of(format_args!("{rule:?}|{bindings:?}|{selected:?}|{graph_identity:?}|{epoch}"))
}

/// 🗺️ A fingerprint of where the rule draws its nodes, which decides where created nodes land.
pub fn layout_digest(layout: &RuleLayout) -> u64 {
    Fingerprint::of(format_args!("{layout:?}"))
}

/// 📊️ What a finished or running preview has found; render, the inspector and apply read only this.
#[derive(Clone, Debug, Default)]
pub struct PreviewResult {
    pub digest: u64,
    pub matches: Vec<Match>,
    pub matches_complete: bool,
    pub explanation: Option<Explanation>,
    pub selected: Option<Match>,
    pub steps: Vec<SharedStep>,
    pub elements: u32,
    pub outcome: Option<Outcome>,
    pub diagnostics: Vec<Diagnostic>,
    pub warnings: Vec<Diagnostic>,
}

impl PreviewResult {
    /// 🏁️ Whether nothing more will be computed.
    pub fn settled(&self) -> bool {
        self.outcome.is_some() || !self.diagnostics.is_empty()
    }

    /// 🌱️ Takes over what `newer` has beyond this result. Matches and steps of one run only ever grow at the end, so a follower
    /// of the same run copies the new ones alone; any other result is taken whole.
    pub fn follow(&mut self, newer: &Self) {
        if self.digest != newer.digest || self.matches.len() > newer.matches.len() || self.steps.len() > newer.steps.len() {
            *self = newer.clone();
            return;
        }
        self.matches.extend_from_slice(&newer.matches[self.matches.len()..]);
        self.steps.extend_from_slice(&newer.steps[self.steps.len()..]);
        self.matches_complete = newer.matches_complete;
        self.explanation = newer.explanation.clone();
        self.selected = newer.selected.clone();
        self.elements = newer.elements;
        self.outcome = newer.outcome.clone();
        self.diagnostics = newer.diagnostics.clone();
        self.warnings = newer.warnings.clone();
    }

    /// 🧺️ The steps up to and including `step`, all of them when `step` is absent.
    pub fn steps_until(&self, step: Option<usize>) -> &[SharedStep] {
        &self.steps[..step.map_or(self.steps.len(), |step| step.min(self.steps.len()))]
    }
}

enum Phase {
    Load { node: usize, edge: usize, graph: Box<PortGraph> },
    Search { graph: Box<PortGraph>, search: Box<MatchSearch> },
    Run(Box<Rewrite>),
    Done,
}

/// ⏯️ One request being answered in budgeted turns.
pub struct PreviewSession {
    request: Arc<PreviewRequest>,
    rule: Option<engine::Rule>,
    bindings: Properties,
    phase: Phase,
    result: PreviewResult,
}

const SLICE: u32 = 64;

impl PreviewSession {
    /// 🆕️ Compiles the request; a rule that cannot run settles at once with its diagnostics.
    pub fn new(request: PreviewRequest) -> Self {
        Self::from_shared(Arc::new(request))
    }

    fn from_shared(request: Arc<PreviewRequest>) -> Self {
        let bindings = effective_bindings(&request.rule, &request.bindings);
        let mut result = PreviewResult { digest: request.digest, selected: request.selected.clone(), ..PreviewResult::default() };
        let rule = match compile_placed_rule(&request.rule, &request.layout) {
            Ok(mut rule) => {
                if request.selected.is_some() {
                    rule.strategy.mode = engine::Mode::Once;
                }
                Some(rule)
            }
            Err(diagnostics) => {
                result.diagnostics = diagnostics;
                None
            }
        };
        let phase = if rule.is_some() { Phase::Load { node: 0, edge: 0, graph: Box::new(PortGraph::new()) } } else { Phase::Done };
        Self { request, rule, bindings, phase, result }
    }

    /// 📊️ What the session has found so far.
    pub fn result(&self) -> &PreviewResult {
        &self.result
    }

    /// 🏁️ Whether no further turn changes the result.
    pub fn is_done(&self) -> bool {
        matches!(self.phase, Phase::Done)
    }

    /// 🛑️ Ends the run and keeps the last valid graph.
    pub fn cancel(&mut self) {
        if let Phase::Run(rewrite) = &mut self.phase {
            rewrite.cancel();
        }
        self.phase = Phase::Done;
        if self.result.diagnostics.is_empty() {
            self.result.outcome.get_or_insert(Outcome::Cancelled);
        }
    }

    fn refuse(&mut self, diagnostics: Vec<Diagnostic>) {
        self.result.diagnostics = diagnostics;
        self.phase = Phase::Done;
    }

    /// ⏩️ Works for about `budget` units and returns the units spent.
    pub fn advance(&mut self, budget: u32) -> u32 {
        let mut spent = 0;
        while spent < budget && !self.is_done() {
            spent += self.slice(SLICE.min(budget - spent));
        }
        spent
    }

    fn slice(&mut self, units: u32) -> u32 {
        match &mut self.phase {
            Phase::Load { node, edge, graph } => {
                let source = self.request.graph.clone();
                let mut left = units;
                while left > 0 && (*node < source.nodes.len() || *edge < source.edges.len()) {
                    let inserted = if *node < source.nodes.len() {
                        *node += 1;
                        graph.insert_node(engine_node(&source.nodes[*node - 1]))
                    } else {
                        *edge += 1;
                        graph.insert_edge(engine_edge(&source.edges[*edge - 1]))
                    };
                    if let Err(problem) = inserted {
                        self.refuse(vec![problem]);
                        return units;
                    }
                    left -= 1;
                }
                if *node == source.nodes.len() && *edge == source.edges.len() {
                    let graph = std::mem::take(graph);
                    match MatchSearch::new(self.rule.as_ref().expect("a loading session has a rule"), &self.bindings) {
                        Ok(search) => self.phase = Phase::Search { graph, search: Box::new(search) },
                        Err(diagnostics) => self.refuse(diagnostics),
                    }
                }
                units - left.min(units.saturating_sub(1))
            }
            Phase::Search { graph, search } => {
                let ready = matches!(search.advance(graph, units), Poll::Ready(_));
                self.result.matches.extend_from_slice(&search.matches()[self.result.matches.len().min(search.matches().len())..]);
                if ready {
                    self.result.matches_complete = true;
                    self.result.explanation = if self.result.matches.is_empty() { search.explanation() } else { None };
                    let graph = std::mem::take(graph);
                    let rule = self.rule.take().expect("a searching session has a rule");
                    match Rewrite::new(*graph, rule, self.bindings.clone(), self.request.selected.clone()) {
                        Ok(rewrite) => self.phase = Phase::Run(Box::new(rewrite)),
                        Err(diagnostics) => self.refuse(diagnostics),
                    }
                }
                units
            }
            Phase::Run(rewrite) => {
                let progress = rewrite.advance(units);
                let fresh = &rewrite.steps()[self.result.steps.len()..];
                self.result.steps.extend(fresh.iter().cloned().map(SharedStep::new));
                self.result.elements = rewrite.graph().len() as u32;
                self.result.warnings = rewrite.warnings().to_vec();
                if let Progress::Done(outcome) = progress {
                    self.result.outcome = Some(outcome);
                    self.phase = Phase::Done;
                }
                units
            }
            Phase::Done => 0,
        }
    }
}

/// 🗂️ The preview state one editor instance keeps.
#[derive(Default)]
pub struct PreviewStore {
    wanted: Option<Arc<PreviewRequest>>,
    session: Option<PreviewSession>,
    shown: Option<PreviewResult>,
    cancelled: Option<PreviewResult>,
    pub selected: Option<usize>,
    pub step: Option<usize>,
    pub scrub_announcement: Option<(usize, usize)>,
    pub epoch: u32,
    pub overrides: Properties,
    pub draft: crate::editor::rewriting::expression_editor::Draft,
    drafted_over: Option<Rule>,
    inputs: u64,
    cancel_requested: bool,
    read_failed: bool,
    requested_epoch: u32,
}

impl PreviewStore {
    /// 🎯️ The fingerprint last asked for.
    pub fn wanted_digest(&self) -> Option<u64> {
        self.wanted.as_ref().map(|request| request.digest)
    }

    /// 🚧️ The step, size and match limits of the wanted rule.
    pub fn limits(&self) -> (u32, u32, u32) {
        self.wanted.as_ref().map_or((0, 0, 0), |request| (request.rule.strategy.limits.steps, request.rule.strategy.limits.elements, request.rule.strategy.limits.matches))
    }

    /// 🔢️ The declared kind of a parameter of the wanted rule.
    pub fn parameter_kind(&self, name: &str) -> Option<semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::schema::rule::ParameterKind> {
        self.wanted.as_ref()?.rule.parameters.iter().find(|parameter| parameter.name == name).map(|parameter| parameter.kind)
    }

    /// 📊️ The newest result there is.
    pub fn shown(&self) -> Option<&PreviewResult> {
        self.cancelled.as_ref().or(self.shown.as_ref())
    }

    /// 🚫️ Whether the working graph could not be read.
    pub fn read_failed(&self) -> bool {
        self.read_failed
    }

    /// 🚫️ Invalidates results when the working graph is unavailable.
    pub fn fail_read(&mut self) {
        self.wanted = None;
        self.session = None;
        self.shown = None;
        self.cancelled = None;
        self.selected = None;
        self.step = None;
        self.scrub_announcement = None;
        self.cancel_requested = false;
        self.read_failed = true;
    }

    /// 🖼️ The steps that belong to the current graph and selected position.
    pub fn displayed_steps(&self) -> &[SharedStep] {
        self.shown().filter(|_| !self.outdated()).map_or(&[], |shown| shown.steps_until(self.step))
    }

    /// 🕸️ Whether the displayed request was computed from this graph.
    pub fn matches_graph(&self, graph: &SemioGraphSnapshot) -> bool {
        !self.outdated() && self.wanted.as_ref().is_some_and(|wanted| wanted.graph.as_ref() == graph)
    }

    /// 👁️ Whether the shown result belongs to the inputs currently rendered.
    pub fn view_current(&self, state: &crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot, graph: &SemioGraphSnapshot) -> bool {
        let Some(wanted) = self.wanted.as_ref() else { return false };
        self.shown().is_some() && self.requested_epoch == self.epoch && self.matches_graph(graph)
            && &wanted.rule == self.draft.preview_rule(&state.rule).as_ref() && wanted.layout == state.rule_layout
            && &wanted.bindings == self.effective_bindings(&state.parameter_bindings).as_ref()
            && wanted.selected.as_ref() == self.selected_match()
    }

    fn effective_bindings<'a>(&self, configured: &'a Properties) -> Cow<'a, Properties> {
        if self.overrides.is_empty() {
            return Cow::Borrowed(configured);
        }
        let mut bindings = configured.clone();
        for (name, value) in &self.overrides {
            bindings.insert(name.clone(), value.clone());
        }
        Cow::Owned(bindings)
    }

    /// 🕰️ Whether the shown result belongs to older inputs.
    pub fn outdated(&self) -> bool {
        self.shown().is_some_and(|shown| Some(shown.digest) != self.wanted_digest())
    }

    /// 🏗️ Whether work is owed: a request without a settled answer.
    pub fn owes_work(&self) -> bool {
        self.wanted.as_ref().is_some_and(|wanted| !self.shown().is_some_and(|shown| shown.digest == wanted.digest && shown.settled()))
    }

    /// 🚥️ Whether a turn has something to do.
    pub fn busy(&self) -> bool {
        self.owes_work()
    }

    /// 🔄️ Records the rule and graph now in front of the user; a change drops the selection and step, which named the old
    /// ones. An expression draft stays unless the committed text under it or the elements it speaks about changed.
    pub fn observe_inputs(&mut self, inputs: u64, rule: &Rule) {
        if std::mem::replace(&mut self.inputs, inputs) != inputs {
            self.selected = None;
            self.step = None;
            self.scrub_announcement = None;
            self.overrides = Properties::new();
            let target = &self.draft.target;
            if !self.drafted_over.as_ref().is_some_and(|before| target.committed(before) == target.committed(rule) && before.nodes == rule.nodes && before.edges == rule.edges) {
                self.draft = crate::editor::rewriting::expression_editor::Draft::of(target.clone());
            }
            self.drafted_over = Some(rule.clone());
        }
    }

    /// 🎯️ Asks for a result; an unchanged request changes nothing, a new one supersedes the running session at once.
    pub fn request(&mut self, request: PreviewRequest) -> bool {
        self.read_failed = false;
        if self.wanted_digest() == Some(request.digest) {
            return false;
        }
        self.session = None;
        self.cancelled = None;
        self.step = None;
        self.scrub_announcement = None;
        self.cancel_requested = false;
        self.requested_epoch = self.epoch;
        self.wanted = Some(Arc::new(request));
        true
    }

    /// 🛑️ Stops the running preview; its inputs stay answered, so it does not start again by itself.
    pub fn cancel(&mut self) {
        self.cancel_requested = true;
    }

    /// 🔁️ Makes unchanged inputs compute once more.
    pub fn restart(&mut self) {
        self.epoch = self.epoch.wrapping_add(1);
    }

    /// ⏩️ One budgeted turn of the wanted request. A new session's empty result never replaces the last one; the first
    /// finding does.
    pub fn advance(&mut self, budget: u32) -> u32 {
        if !self.owes_work() {
            self.session = None;
            return 0;
        }
        let wanted = self.wanted.as_ref().expect("owed work has a request");
        if self.cancel_requested && self.session.is_none() {
            self.cancel_requested = false;
            self.cancelled = Some(PreviewResult { digest: wanted.digest, outcome: Some(Outcome::Cancelled), ..Default::default() });
            return 1;
        }
        let session = self.session.get_or_insert_with(|| PreviewSession::from_shared(Arc::clone(wanted)));
        let spent = if std::mem::take(&mut self.cancel_requested) {
            session.cancel();
            1
        } else {
            session.advance(budget)
        };
        let result = session.result();
        let found = result.settled() || result.matches_complete || !result.matches.is_empty();
        let marker = |result: &PreviewResult| (result.digest, result.matches.len(), result.matches_complete, result.steps.len(), result.elements, result.outcome.clone(), result.diagnostics.len(), result.warnings.len());
        if found && self.shown.as_ref().map(marker) != Some(marker(result)) {
            self.shown.get_or_insert_with(PreviewResult::default).follow(result);
        }
        if session.is_done() {
            self.session = None;
        }
        spent
    }

    /// 👈️ The selected match, clamped to what there is.
    pub fn selected_match(&self) -> Option<&Match> {
        self.shown.as_ref().zip(self.selected).and_then(|(shown, index)| shown.matches.get(index))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
