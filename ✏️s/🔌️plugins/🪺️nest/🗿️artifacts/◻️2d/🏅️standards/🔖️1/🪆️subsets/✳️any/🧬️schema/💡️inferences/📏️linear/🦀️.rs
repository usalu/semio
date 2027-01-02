//! 📏️ Stock-independent linear document, events and checkpointed solve service.

use crate::schema::snapshot::{Nest2dInstanceKey, Nest2dLinearElement, Nest2dLinearPriority, Nest2dLinearSnapshot, Nest2dPoint};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_plugin_nest_engine::linear::{Element, Nester, NesterPreparation, NesterWarmPreparation, Pin, Point, Priority, Problem, Refusal, Step, WarmPlacement};
use semio_s_plugin_nest_engine::foundation::InstanceId;
use std::collections::BTreeMap;

/// ✍️ An authored change to the linear problem.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
pub enum Nest2dLinearEvent { SetCurve(Vec<Nest2dPoint>), SetElements(Vec<Nest2dLinearElement>), SetGap(f64) }

pub use crate::schema::snapshot::{Nest2dLinearPlacement, Nest2dLinearResult};

fn point(p: Nest2dPoint) -> Point { Point { x: p[0], y: p[1] } }

/// 📚️ Immutable linear input accessible without self-referential borrows.
pub trait LinearSolveSource {
    /// 📏️ The unchanged authored plan.
    fn plan(&self) -> &Nest2dLinearSnapshot;
    /// 📌️ Captured placements eligible for warm replay.
    fn accepted(&self) -> &[Nest2dLinearPlacement];
    /// 🔢️ Number of rows to inspect, including rows not currently visible.
    fn accepted_len(&self) -> usize { self.accepted().len() }
    /// 👁️ Borrows the next captured row; callers inspect indices in order.
    fn accepted_row(&mut self, index: usize) -> Option<LinearPreviewRow<'_>> {
        self.accepted().get(index).map(|row| LinearPreviewRow { part_id: &row.instance.part_id, copy: row.instance.copy, distance: row.distance, translation: row.translation, angle: row.angle, visible: true })
    }
}

/// 🧵️ Borrowed input for synchronous callers.
pub struct BorrowedLinearSolveSource<'a> { plan: &'a Nest2dLinearSnapshot, accepted: &'a [Nest2dLinearPlacement] }

impl<'a> BorrowedLinearSolveSource<'a> {
    /// 🪡️ Borrows the authored plan and accepted placements.
    pub fn new(plan: &'a Nest2dLinearSnapshot, accepted: &'a [Nest2dLinearPlacement]) -> Self { Self { plan, accepted } }
}

impl LinearSolveSource for BorrowedLinearSolveSource<'_> {
    fn plan(&self) -> &Nest2dLinearSnapshot { self.plan }
    fn accepted(&self) -> &[Nest2dLinearPlacement] { self.accepted }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum InputPhase { Elements, Warm, Curve, StartEngine, PrepareEngine, WarmAdmission, Ordering, Done }

/// ⏱️ Prepares the input rows and the solver under the same cooperative credits.
pub struct LinearSolvePreparation<S: LinearSolveSource> {
    source: S,
    phase: InputPhase,
    next: usize,
    processed: usize,
    total: usize,
    ids: BTreeMap<String, u32>,
    names: Vec<String>,
    elements: Vec<Element>,
    pins: Vec<Pin>,
    warm: Vec<WarmPlacement>,
    setup: Option<NesterPreparation>,
    warm_engine: Option<NesterWarmPreparation<std::vec::IntoIter<WarmPlacement>>>,
    warm_total: usize,
    ordering_engine: Option<Nester>,
    curve: Vec<Point>,
}

impl<S: LinearSolveSource> LinearSolvePreparation<S> {
    /// 🆕️ Starts without copying input rows.
    pub fn new(source: S) -> Self {
        let total = source.plan().elements.len().saturating_add(source.accepted_len()).saturating_add(source.plan().curve.len());
        Self { source, phase: InputPhase::Elements, next: 0, processed: 0, total, ids: BTreeMap::new(), names: Vec::new(), elements: Vec::new(), pins: Vec::new(), warm: Vec::new(), setup: None, warm_engine: None, warm_total: 0, ordering_engine: None, curve: Vec::new() }
    }

    /// 🧹️ Retires prepared rows per credit while retaining the source until this owner is dropped.
    pub fn retire(&mut self, credits: usize) -> bool {
        for _ in 0..credits {
            if self.ids.pop_first().is_some() || self.names.pop().is_some() || self.elements.pop().is_some() || self.pins.pop().is_some() || self.warm.pop().is_some() || self.curve.pop().is_some() { continue; }
            if let Some(setup) = self.setup.as_mut() {
                if setup.retire(1) { self.setup = None; }
                continue;
            }
            if let Some(engine) = self.ordering_engine.as_mut() {
                if engine.retire(1) { self.ordering_engine = None; }
                continue;
            }
            if let Some(engine) = self.warm_engine.as_mut() {
                if engine.retire(1) { self.warm_engine = None; }
                continue;
            }
            return true;
        }
        false
    }

    fn begin_ordering(&mut self, mut nester: Nester) {
        let priority = match self.source.plan().priority { Nest2dLinearPriority::Input => Priority::Input, Nest2dLinearPriority::LongestFirst => Priority::LongestFirst, Nest2dLinearPriority::ShortestFirst => Priority::ShortestFirst };
        nester.start_order(priority);
        if priority != Priority::Input { self.total = self.total.saturating_add(self.source.plan().elements.len().saturating_mul(2)); }
        self.ordering_engine = Some(nester);
        self.phase = InputPhase::Ordering;
    }

    /// 📊️ Completed and total work from input preparation through ordering.
    pub fn progress(&self) -> (usize, usize) { (self.processed, self.total) }

    /// 📌️ Warm rows and occupancy intervals completed during replay.
    pub fn warm_progress(&self) -> Option<(usize, usize)> { self.warm_engine.as_ref().map(|engine| { let (done, total) = engine.occupancy_progress().unwrap_or_default(); (engine.progress() + done, self.warm_total + total) }) }

    /// ⏭️ Spends credits on input rows, solver preparation, warm admission and ordering.
    pub fn advance(&mut self, credits: usize) -> Result<Option<LinearSolve>, Refusal> {
        for _ in 0..credits {
            match self.phase {
                InputPhase::Elements => {
                    let Some(element) = self.source.plan().elements.get(self.next) else { self.phase = InputPhase::Warm; self.next = 0; continue };
                    if element.part_id.is_empty() { return Err(Refusal::Element); }
                    let part = *self.ids.entry(element.part_id.clone()).or_insert_with(|| { let id = self.names.len() as u32; self.names.push(element.part_id.clone()); id });
                    let instance = InstanceId::new(part, element.copy);
                    if let Some(distance) = element.pinned_distance { self.pins.push(Pin { instance, distance }); }
                    self.elements.push(Element { instance, start: point(element.start), end: point(element.end) });
                }
                InputPhase::Warm => {
                    let Some(row) = self.source.accepted_row(self.next) else { self.phase = InputPhase::Curve; self.next = 0; continue };
                    if let Some(&part) = self.ids.get(row.part_id).filter(|_| row.visible) {
                        self.warm.push(WarmPlacement { instance: InstanceId::new(part, row.copy), distance: row.distance, angle: row.angle, translation: point(row.translation) });
                    }
                }
                InputPhase::Curve => {
                    let Some(&vertex) = self.source.plan().curve.get(self.next) else { self.phase = InputPhase::StartEngine; self.next = 0; continue };
                    self.curve.push(point(vertex));
                }
                InputPhase::StartEngine => {
                    let problem = Problem { curve: std::mem::take(&mut self.curve), elements: std::mem::take(&mut self.elements), gap: self.source.plan().gap };
                    let setup = NesterPreparation::new(problem, std::mem::take(&mut self.pins));
                    self.total = self.total.saturating_add(setup.progress().1);
                    self.setup = Some(setup);
                    self.phase = InputPhase::PrepareEngine;
                    continue;
                }
                InputPhase::PrepareEngine => {
                    let setup = self.setup.as_mut().expect("linear preparation exists");
                    let before = setup.progress().0;
                    let nester = setup.advance(1)?;
                    self.processed += setup.progress().0 - before;
                    let Some(nester) = nester else { continue };
                    self.setup = None;
                    if self.warm.is_empty() {
                        self.begin_ordering(nester);
                        continue;
                    }
                    self.warm_total = self.warm.len();
                    self.total = self.total.saturating_add(self.warm_total);
                    let engine = Nester::prepare_warm_from(nester, std::mem::take(&mut self.warm).into_iter());
                    self.warm_total = self.warm_total.saturating_add(engine.index_total());
                    self.total = self.total.saturating_add(engine.index_total());
                    self.warm_engine = Some(engine);
                    self.phase = InputPhase::WarmAdmission;
                    continue;
                }
                InputPhase::WarmAdmission => {
                    let preparation = self.warm_engine.as_mut().expect("warm admission exists");
                    let before = preparation.progress();
                    let occupancy_before = preparation.occupancy_progress();
                    let nester = preparation.advance(1);
                    self.processed += preparation.progress() - before;
                    if let Some((done, total)) = preparation.occupancy_progress() {
                        if occupancy_before.is_none() { self.total = self.total.saturating_add(total); }
                        self.processed += done - occupancy_before.map_or(0, |(done, _)| done);
                    }
                    if let Some(nester) = nester {
                        self.warm_engine = None;
                        self.begin_ordering(nester);
                    }
                    continue;
                }
                InputPhase::Ordering => {
                    let engine = self.ordering_engine.as_mut().expect("ordering exists");
                    let done = engine.advance_order(1);
                    self.processed = self.processed.saturating_add(1).min(self.total);
                    if done {
                        self.phase = InputPhase::Done;
                        let nester = self.ordering_engine.take().expect("ordering exists");
                        return Ok(Some(LinearSolve::from_nester(nester, std::mem::take(&mut self.names), self.source.plan())));
                    }
                    continue;
                }
                InputPhase::Done => return Ok(None),
            }
            self.next += 1;
            self.processed += 1;
        }
        Ok(None)
    }
}

fn prepare(snapshot: &Nest2dLinearSnapshot, accepted: &[Nest2dLinearPlacement]) -> Result<(Nester, Vec<String>), Refusal> {
    let mut preparation = LinearSolvePreparation::new(BorrowedLinearSolveSource::new(snapshot, accepted));
    loop {
        if let Some(solve) = preparation.advance(usize::MAX)? { return Ok((solve.nester, solve.names)); }
    }
}

/// ✍️ Applies one event atomically after validating the resulting document.
pub fn apply(snapshot: &Nest2dLinearSnapshot, event: Nest2dLinearEvent) -> Result<Nest2dLinearSnapshot, Refusal> {
    let mut next = snapshot.clone();
    match event { Nest2dLinearEvent::SetCurve(curve) => next.curve = curve, Nest2dLinearEvent::SetElements(elements) => next.elements = elements, Nest2dLinearEvent::SetGap(gap) => next.gap = gap }
    prepare(&next, &[])?;
    Ok(next)
}

/// 📍️ One borrowed preview row; invisible rows still cost one iterator step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinearPreviewRow<'a> {
    pub part_id: &'a str,
    pub copy: u32,
    pub distance: f64,
    pub translation: [f64; 2],
    pub angle: f64,
    pub visible: bool,
}

/// 🧵️ A frozen solve and target plan used as a source for incremental warm preparation.
pub struct LiveLinearSolveSource {
    plan: std::sync::Arc<Nest2dLinearSnapshot>,
    solve: std::sync::Arc<LinearSolve>,
    next: usize,
    warm: Option<InstanceId>,
    staged: Option<usize>,
}

impl LiveLinearSolveSource {
    /// 🌱️ Retains the exact target and live source without collecting their rows.
    pub fn new(plan: std::sync::Arc<Nest2dLinearSnapshot>, solve: std::sync::Arc<LinearSolve>) -> Option<Self> {
        if solve.cancelled { return None; }
        Some(Self { plan, solve, next: 0, warm: None, staged: None })
    }
}

impl LinearSolveSource for LiveLinearSolveSource {
    fn plan(&self) -> &Nest2dLinearSnapshot { &self.plan }
    fn accepted(&self) -> &[Nest2dLinearPlacement] { &[] }
    fn accepted_len(&self) -> usize { self.solve.result.placements.len().saturating_add(self.solve.staged.len()).saturating_add(self.solve.nester.warm_placement_count()) }
    fn accepted_row(&mut self, index: usize) -> Option<LinearPreviewRow<'_>> {
        if index != self.next { return None; }
        if let Some(row) = self.solve.result.placements.get(index) {
            self.next += 1;
            return Some(LinearPreviewRow { part_id: &row.instance.part_id, copy: row.instance.copy, distance: row.distance, translation: row.translation, angle: row.angle, visible: true });
        }
        if let Some((index, row)) = self.solve.staged_row_after(self.staged) {
            self.staged = Some(index);
            self.next += 1;
            return Some(row);
        }
        let (row, visible) = self.solve.nester.warm_placement_after(self.warm)?;
        let visible = self.solve.warm_visible(row.instance, visible);
        self.warm = Some(row.instance);
        self.next += 1;
        Some(LinearPreviewRow { part_id: &self.solve.names[row.instance.part as usize], copy: row.instance.copy, distance: row.distance, translation: [row.translation.x, row.translation.y], angle: row.angle, visible })
    }
}

/// 🏃️ A bounded, cancellable solve with an observable partial result.
pub struct LinearSolve {
    nester: Nester,
    names: Vec<String>,
    result: Nest2dLinearResult,
    total: usize,
    cancelled: bool,
    staged: BTreeMap<usize, Step>,
    processed: usize,
    ordered: bool,
}

impl LinearSolve {
    /// 🧹️ Retires one owned row per credit before releasing backing allocations.
    pub fn retire(&mut self, credits: usize) -> bool {
        for _ in 0..credits {
            if self.names.pop().is_some() || self.result.placements.pop().is_some() || self.result.unplaced.pop().is_some() || self.staged.pop_first().is_some() { continue; }
            if self.nester.retire(1) { return true; }
        }
        false
    }

    fn from_nester(nester: Nester, names: Vec<String>, snapshot: &Nest2dLinearSnapshot) -> Self {
        Self { nester, names, result: Nest2dLinearResult::default(), total: snapshot.elements.len(), cancelled: false, staged: BTreeMap::new(), processed: 0, ordered: snapshot.priority != Nest2dLinearPriority::Input }
    }

    /// 🆕️ Validates the input and starts a fresh solve.
    pub fn new(snapshot: &Nest2dLinearSnapshot) -> Result<Self, Refusal> {
        Self::with_warm(snapshot, &[])
    }

    /// ♻️ Starts a fill with compatible accepted placements held in place.
    pub fn with_warm(snapshot: &Nest2dLinearSnapshot, accepted: &[Nest2dLinearPlacement]) -> Result<Self, Refusal> {
        let (nester, names) = prepare(snapshot, accepted)?;
        Ok(Self::from_nester(nester, names, snapshot))
    }

    /// ♻️ Builds an independent fill from the current visible placements; preparation is synchronous.
    pub fn restart_fill(&self, snapshot: &Nest2dLinearSnapshot) -> Result<Option<Self>, Refusal> {
        if self.cancelled { return Ok(None); }
        let current = self.display_result();
        Self::with_warm(snapshot, &current.placements).map(Some)
    }

    /// 👁️ Returns the placements and unplaced instances computed so far.
    pub fn result(&self) -> &Nest2dLinearResult { &self.result }

    fn staged_row(&self, step: &Step) -> LinearPreviewRow<'_> {
        let (id, distance, translation, angle, visible) = match *step {
            Step::Placed(p) => (p.instance, p.distance, [p.translation.x, p.translation.y], p.angle, true),
            Step::Unplaced(id) => (id, 0.0, [0.0, 0.0], 0.0, false),
            Step::Done => unreachable!(),
        };
        LinearPreviewRow { part_id: &self.names[id.part as usize], copy: id.copy, distance, translation, angle, visible }
    }

    fn staged_row_after(&self, after: Option<usize>) -> Option<(usize, LinearPreviewRow<'_>)> {
        use std::ops::Bound::{Excluded, Unbounded};
        let (index, step) = match after { Some(index) => self.staged.range((Excluded(index), Unbounded)).next(), None => self.staged.iter().next() }?;
        Some((*index, self.staged_row(step)))
    }

    fn warm_visible(&self, instance: InstanceId, pending: bool) -> bool {
        pending && self.nester.warm_authored_index(instance).is_none_or(|index| !self.staged.contains_key(&index))
    }

    /// 🧵️ Visits published, staged and retained warm rows without collecting them.
    pub fn preview_rows(&self) -> impl Iterator<Item = LinearPreviewRow<'_>> {
        let placed = self.result.placements.iter().map(|row| LinearPreviewRow { part_id: &row.instance.part_id, copy: row.instance.copy, distance: row.distance, translation: row.translation, angle: row.angle, visible: true });
        let staged = self.staged.values().map(|step| self.staged_row(step));
        let warm = self.nester.warm_placement_states().map(|(row, pending)| LinearPreviewRow { part_id: &self.names[row.instance.part as usize], copy: row.instance.copy, distance: row.distance, translation: [row.translation.x, row.translation.y], angle: row.angle, visible: self.warm_visible(row.instance, pending) });
        placed.chain(staged).chain(warm)
    }

    /// 👁️ Previews computed and accepted placements, including staged rows.
    pub fn display_result(&self) -> std::borrow::Cow<'_, Nest2dLinearResult> {
        if self.staged.is_empty() && (self.result.placements.len() + self.result.unplaced.len() == self.total || self.nester.warm_placements().next().is_none()) {
            return std::borrow::Cow::Borrowed(&self.result);
        }
        let mut result = self.result.clone();
        for row in self.preview_rows().skip(self.result.placements.len()) {
            if !row.visible { continue; }
            result.placements.push(Nest2dLinearPlacement {
                instance: Nest2dInstanceKey { part_id: row.part_id.to_owned(), copy: row.copy },
                distance: row.distance,
                translation: row.translation,
                angle: row.angle,
            });
        }
        std::borrow::Cow::Owned(result)
    }

    /// 🔢️ Returns completed and total solve work; reordered solves include publication.
    pub fn progress(&self) -> (usize, usize) {
        let published = self.result.placements.len() + self.result.unplaced.len();
        if self.ordered { (self.processed + published, self.total.saturating_mul(2)) } else { (published, self.total) }
    }

    /// 🛑️ Cancels this solve, preserving its last partial result.
    pub fn cancel(&mut self) { self.cancelled = true; }

    /// ⏭️ Processes at most `limit` instances and reports whether the solve is complete.
    pub fn advance(&mut self, limit: usize) -> bool {
        if self.cancelled { return false; }
        for _ in 0..limit {
            let prefix = self.result.placements.len() + self.result.unplaced.len();
            if prefix == self.total { break; }
            let step = if let Some(step) = self.staged.remove(&prefix) { Some(step) } else if self.processed < self.total {
                let (index, step) = self.nester.advance_indexed();
                if step == Step::Done { break; }
                self.processed += 1;
                if index == prefix { Some(step) } else { self.staged.insert(index, step); None }
            } else { None };
            match step {
                Some(Step::Unplaced(id)) => self.result.unplaced.push(Nest2dInstanceKey { part_id: self.names[id.part as usize].clone(), copy: id.copy }),
                Some(Step::Placed(p)) => self.result.placements.push(Nest2dLinearPlacement { instance: Nest2dInstanceKey { part_id: self.names[p.instance.part as usize].clone(), copy: p.instance.copy }, distance: p.distance, translation: [p.translation.x, p.translation.y], angle: p.angle }),
                _ => {}
            }
            self.nester.publish_prefix(self.result.placements.len() + self.result.unplaced.len());
        }
        self.result.placements.len() + self.result.unplaced.len() == self.total
    }
}

/// 🚦️ The outcome of examining at most one retained preview row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinearPreviewCaptureStep { Row, Done, Refused, Cancelled }

/// 🧵️ A retained, immutable solve and a resumable cursor over its displayed rows.
pub struct LinearPreviewCapture {
    source: std::sync::Arc<LinearSolve>,
    placed: usize,
    warm: Option<InstanceId>,
    staged: Option<usize>,
    state: LinearPreviewCaptureStep,
}

impl LinearPreviewCapture {
    /// 🆕️ Keeps a frozen solve alive without copying its rows.
    pub fn new(source: std::sync::Arc<LinearSolve>) -> Self {
        Self { source, placed: 0, warm: None, staged: None, state: LinearPreviewCaptureStep::Row }
    }

    /// ⏭️ Visits one row, including invisible warm rows, or reports a terminal state.
    pub fn advance(&mut self, accept: impl FnOnce(LinearPreviewRow<'_>) -> bool) -> LinearPreviewCaptureStep {
        if self.state != LinearPreviewCaptureStep::Row { return self.state; }
        if let Some(row) = self.source.result.placements.get(self.placed) {
            let row = LinearPreviewRow { part_id: &row.instance.part_id, copy: row.instance.copy, distance: row.distance, translation: row.translation, angle: row.angle, visible: true };
            if !accept(row) { self.state = LinearPreviewCaptureStep::Refused; } else { self.placed += 1; }
        } else if let Some((index, row)) = self.source.staged_row_after(self.staged) {
            if !accept(row) { self.state = LinearPreviewCaptureStep::Refused; } else { self.staged = Some(index); }
        } else if let Some((row, visible)) = self.source.nester.warm_placement_after(self.warm) {
            let identity = row.instance;
            let visible = self.source.warm_visible(identity, visible);
            let row = LinearPreviewRow { part_id: &self.source.names[identity.part as usize], copy: identity.copy, distance: row.distance, translation: [row.translation.x, row.translation.y], angle: row.angle, visible };
            if !accept(row) { self.state = LinearPreviewCaptureStep::Refused; } else { self.warm = Some(identity); }
        } else { self.state = LinearPreviewCaptureStep::Done; }
        self.state
    }

    /// 🛑️ Stops further visits without dropping the retained source.
    pub fn cancel(&mut self) { if self.state == LinearPreviewCaptureStep::Row { self.state = LinearPreviewCaptureStep::Cancelled; } }

    /// 📦️ Returns the retained source for explicit ownership transfer.
    pub fn into_source(self) -> std::sync::Arc<LinearSolve> { self.source }
}

/// 🧾️ Checks that a proposed fill still preserves the compatible accepted placements.
pub fn preserves_warm<'a>(
    plan: &Nest2dLinearSnapshot,
    accepted: &[Nest2dLinearPlacement],
    rows: impl Iterator<Item = &'a Nest2dLinearPlacement>,
) -> bool {
    if accepted.is_empty() { return true; }
    let Ok((solver, names)) = prepare(plan, accepted) else { return false; };
    let rows: BTreeMap<_, _> = rows.map(|row| ((row.instance.part_id.as_str(), row.instance.copy), row)).collect();
    let mut warm = solver.warm_placements();
    warm.all(|seed| {
        rows.get(&(names[seed.instance.part as usize].as_str(), seed.instance.copy)).is_some_and(|row| {
            row.distance == seed.distance && row.angle == seed.angle && point(row.translation) == seed.translation
        })
    })
}

/// 🧮️ Solves one element at a time; cancellation returns no partial result.
pub fn solve(snapshot: &Nest2dLinearSnapshot, cancelled: &mut dyn FnMut() -> bool) -> Result<Option<Nest2dLinearResult>, Refusal> {
    let mut job = LinearSolve::new(snapshot)?;
    loop {
        if cancelled() { return Ok(None); }
        if job.advance(1) { return Ok(Some(job.result)); }
    }
}

thread_local! {
    static PREVIEW: std::cell::RefCell<Option<(Nest2dLinearSnapshot, std::sync::Arc<Nest2dLinearResult>)>> = const { std::cell::RefCell::new(None) };
}

/// 🖼️ Reuses one immutable preview per thread while the input is unchanged.
pub fn preview(snapshot: &Nest2dLinearSnapshot) -> Result<std::sync::Arc<Nest2dLinearResult>, Refusal> {
    PREVIEW.with(|cache| {
        if let Some((previous, result)) = cache.borrow().as_ref() {
            if previous == snapshot { return Ok(result.clone()); }
        }
        let result = std::sync::Arc::new(solve(snapshot, &mut || false)?.expect("uncancelled linear preview"));
        *cache.borrow_mut() = Some((snapshot.clone(), result.clone()));
        Ok(result)
    })
}

/// ⏱️ Previews a small idle plan without blocking a render on a large solve.
pub fn idle_preview(snapshot: &Nest2dLinearSnapshot) -> Option<std::sync::Arc<Nest2dLinearResult>> {
    if snapshot.elements.len() > 128 || snapshot.curve.len() > 1024 { return None; }
    preview(snapshot).ok()
}

pub use crate::schema::snapshot::linear_result_matches as result_matches;

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot() -> Nest2dLinearSnapshot {
        Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0.0, 0.0], [4.0, 0.0], [4.0, 6.0]], elements: vec![Nest2dLinearElement { part_id: "beam".into(), copy: 0, start: [0.0, 0.0], end: [3.0, 0.0], pinned_distance: None }, Nest2dLinearElement { part_id: "beam".into(), copy: 1, start: [0.0, 0.0], end: [2.0, 0.0], pinned_distance: None }], gap: 0.0 }
    }

    #[test]
    fn warm_input_preparation_resumes_and_preserves_owned_source() {
        #[derive(semio_framework_value_derive::FromValue)]
        #[value(rename_all = "camelCase")]
        struct Fixture { old_length: f64, new_length: f64, sizes: Vec<f64>, warm_distances: Vec<f64>, filled_distances: Vec<f64>, elements: u32, warm_rows: u32, curve_points: u32, credits_per_turn: u32, index_rows: u32, occupancy_rows: u32, total_rows: u32 }
        struct Source { plan: std::sync::Arc<Nest2dLinearSnapshot>, warm: std::sync::Arc<Vec<Nest2dLinearPlacement>> }
        impl LinearSolveSource for Source {
            fn plan(&self) -> &Nest2dLinearSnapshot { &self.plan }
            fn accepted(&self) -> &[Nest2dLinearPlacement] { &self.warm }
        }
        let fixture: Fixture = semio_framework_pack_json::from_json_str(include_str!("🧪️tests/🧫️fixtures/input-preparation.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mut plan = Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0., 0.], [fixture.old_length, 0.]], elements: fixture.sizes.iter().enumerate().map(|(copy, size)| Nest2dLinearElement { part_id: "beam".into(), copy: copy as u32, start: [0., 0.], end: [*size, 0.], pinned_distance: None }).collect(), gap: 0. };
        let mut initial = LinearSolve::new(&plan).unwrap();
        assert!(initial.advance(fixture.elements as usize));
        let warm = std::sync::Arc::new(initial.result().placements.clone());
        assert_eq!(warm.iter().map(|row| row.distance).collect::<Vec<_>>(), fixture.warm_distances);
        plan.curve[1][0] = fixture.new_length;
        let plan = std::sync::Arc::new(plan);
        let total = (fixture.elements + 2 * fixture.warm_rows + fixture.curve_points + fixture.index_rows + fixture.occupancy_rows) as usize;
        assert_eq!(total, fixture.total_rows as usize);
        for cut in 0..total + 5 {
            let mut cursor = LinearSolvePreparation::new(Source { plan: plan.clone(), warm: warm.clone() });
            assert!(cursor.advance(0).unwrap().is_none());
            for _ in 0..cut { assert!(cursor.advance(1).unwrap().is_none()); }
            assert!(!cursor.retire(0));
            while !cursor.retire(1) {}
            drop(cursor);
            assert_eq!(std::sync::Arc::strong_count(&plan), 1);
        }
        let mut cursor = LinearSolvePreparation::new(Source { plan: plan.clone(), warm: warm.clone() });
        let mut result = loop {
            let before = cursor.progress().0;
            let step = cursor.advance(fixture.credits_per_turn as usize).unwrap();
            assert!(cursor.progress().0.saturating_sub(before) <= fixture.credits_per_turn as usize);
            if let Some(result) = step { break result; }
        };
        assert_eq!(cursor.progress(), (total, total));
        assert_eq!(result.display_result().placements, *warm);
        assert!(result.advance(fixture.elements as usize));
        assert_eq!(result.result().placements.iter().map(|row| row.distance).collect::<Vec<_>>(), fixture.filled_distances);
        let mut batch = LinearSolve::with_warm(&plan, &warm).unwrap();
        assert!(batch.advance(fixture.elements as usize));
        assert_eq!(batch.result().placements, result.result().placements);
    }

    #[test]
    fn current_preview_can_seed_an_independent_fill_transition() {
        #[derive(semio_framework_value_derive::FromValue)]
        #[value(rename_all = "camelCase")]
        struct Fixture { old_length: f64, new_length: f64, sizes: Vec<f64>, current_distances: Vec<f64>, filled_distances: Vec<f64>, processed_before_restart: u32, preview_copies: Vec<Vec<u32>>, examined_rows: Vec<u32> }
        let fixture: Fixture = semio_framework_pack_json::from_json_str(include_str!("🧪️tests/🧫️fixtures/active-fill-transition.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mut plan = Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0., 0.], [fixture.old_length, 0.]], elements: fixture.sizes.iter().enumerate().map(|(copy, size)| Nest2dLinearElement { part_id: "beam".into(), copy: copy as u32, start: [0., 0.], end: [*size, 0.], pinned_distance: None }).collect(), gap: 0. };
        let mut active = LinearSolve::new(&plan).unwrap();
        assert!(active.advance(3));
        let held = active.display_result().placements.clone();
        assert_eq!(held.iter().map(|row| row.distance).collect::<Vec<_>>(), fixture.current_distances);
        plan.curve[1][0] = fixture.new_length;
        let mut fill = active.restart_fill(&plan).unwrap().unwrap();
        assert_eq!(active.result().placements, held);
        assert_eq!(fill.display_result().placements, held);
        assert!(!fill.advance(fixture.processed_before_restart as usize));
        assert!(fill.advance(3));
        assert_eq!(fill.result().placements.iter().map(|row| row.distance).collect::<Vec<_>>(), fixture.filled_distances);
        let mut stream = LinearSolve::with_warm(&plan, &held).unwrap();
        for (index, expected) in fixture.preview_copies.iter().enumerate() {
            let rows: Vec<_> = stream.preview_rows().collect();
            assert_eq!(rows.len(), fixture.examined_rows[index] as usize);
            let visible = rows.iter().filter(|row| row.visible).map(|row| row.copy).collect::<Vec<_>>();
            assert_eq!(&visible, expected);
            assert_eq!(visible, stream.display_result().placements.iter().map(|row| row.instance.copy).collect::<Vec<_>>());
            if index + 1 < fixture.preview_copies.len() { stream.advance(1); }
        }
        for (index, expected) in fixture.preview_copies.iter().enumerate() {
            let mut source = LinearSolve::with_warm(&plan, &held).unwrap();
            source.advance(index);
            let mut capture = LinearPreviewCapture::new(std::sync::Arc::new(source));
            let mut visible = Vec::new();
            for _ in 0..fixture.examined_rows[index] {
                assert_eq!(capture.advance(|row| { if row.visible { visible.push(row.copy); } true }), LinearPreviewCaptureStep::Row);
            }
            assert_eq!(capture.advance(|_| unreachable!()), LinearPreviewCaptureStep::Done);
            assert_eq!(&visible, expected);
        }
        for index in 0..fixture.preview_copies.len() {
            let mut active = LinearSolve::with_warm(&plan, &held).unwrap();
            active.advance(index);
            let expected = active.display_result().placements.clone();
            let active = std::sync::Arc::new(active);
            let live = LiveLinearSolveSource::new(std::sync::Arc::new(plan.clone()), active.clone()).unwrap();
            let mut preparation = LinearSolvePreparation::new(live);
            let mut result = loop {
                if let Some(result) = preparation.advance(1).unwrap() { break result; }
            };
            assert_eq!(result.display_result().placements, expected);
            assert!(result.advance(plan.elements.len()));
            assert_eq!(result.result().placements.iter().map(|row| row.distance).collect::<Vec<_>>(), fixture.filled_distances);
            assert_eq!(active.display_result().placements, expected);
        }
        let source = std::sync::Arc::new(LinearSolve::with_warm(&plan, &held).unwrap());
        let mut cancelled = LinearPreviewCapture::new(source.clone());
        cancelled.cancel();
        assert_eq!(cancelled.advance(|_| unreachable!()), LinearPreviewCaptureStep::Cancelled);
        assert!(std::sync::Arc::ptr_eq(&cancelled.into_source(), &source));
        let mut refused = LinearPreviewCapture::new(source);
        assert_eq!(refused.advance(|_| false), LinearPreviewCaptureStep::Refused);
        assert_eq!(refused.advance(|_| unreachable!()), LinearPreviewCaptureStep::Refused);
        let mut partially_replayed = LinearSolve::with_warm(&plan, &held).unwrap();
        assert!(!partially_replayed.advance(1));
        assert_eq!(partially_replayed.display_result().placements.len(), held.len());
        let restarted = partially_replayed.restart_fill(&plan).unwrap().unwrap();
        assert_eq!(restarted.display_result().placements.len(), held.len());
        partially_replayed.cancel();
        assert!(partially_replayed.restart_fill(&plan).unwrap().is_none());
    }

    #[test]
    fn bounded_solve_publishes_progress_and_stops_after_cancel() {
        let input = snapshot();
        let mut job = LinearSolve::new(&input).unwrap();
        assert_eq!(job.progress(), (0, 2));
        assert!(!job.advance(1));
        assert_eq!(job.progress(), (1, 2));
        assert_eq!(job.result().placements[0].distance, 1.5);
        job.cancel();
        assert!(!job.advance(100));
        assert_eq!(job.progress(), (1, 2));
        let mut replacement = LinearSolve::new(&input).unwrap();
        assert!(replacement.advance(2));
        assert_eq!(replacement.result(), &solve(&input, &mut || false).unwrap().unwrap());
    }

    #[test]
    fn preview_reuses_only_an_unchanged_snapshot() {
        let first = snapshot();
        let a = preview(&first).unwrap();
        let b = preview(&first).unwrap();
        assert!(std::sync::Arc::ptr_eq(&a, &b));
        let changed = apply(&first, Nest2dLinearEvent::SetGap(1.0)).unwrap();
        let c = preview(&changed).unwrap();
        assert!(!std::sync::Arc::ptr_eq(&a, &c));
    }

    #[test]
    fn edits_change_a_checkpointed_solve_without_stock() {
        let original = snapshot();
        let result = solve(&original, &mut || false).unwrap().unwrap();
        assert_eq!(result.placements.len(), 2);
        assert_eq!(result.placements[1].instance.part_id, "beam");
        assert_eq!(result.placements[1].distance, 5.0);
        let changed = apply(&original, Nest2dLinearEvent::SetCurve(vec![[0.0, 0.0], [3.0, 0.0]])).unwrap();
        let result = solve(&changed, &mut || false).unwrap().unwrap();
        assert_eq!(result.unplaced.len(), 1);
        assert!(solve(&original, &mut || true).unwrap().is_none());
        assert!(apply(&original, Nest2dLinearEvent::SetGap(-1.0)).is_err());
        assert_eq!(original.gap, 0.0);
    }
    #[test]
    fn pin_move_unpin_recomputes_other_elements() {
        let mut original = snapshot();
        original.curve = vec![[0.0, 0.0], [20.0, 0.0]];
        original.elements[1].pinned_distance = Some(3.0);
        assert_eq!(solve(&original, &mut || false).unwrap().unwrap().placements[1].distance, 3.0);
        let mut moved = original.clone();
        moved.elements[1].pinned_distance = Some(10.0);
        assert_eq!(solve(&moved, &mut || false).unwrap().unwrap().placements[1].distance, 10.0);
        moved.elements[1].pinned_distance = None;
        assert_ne!(solve(&moved, &mut || false).unwrap().unwrap().placements[1].distance, 10.0);
    }

    #[test]
    fn priority_fixture_preserves_authored_prefix_and_pin() {
        #[derive(semio_framework_value_derive::FromValue)]
        #[value(rename_all = "camelCase")]
        struct Fixture { curve_length: f64, gap: f64, elements: Vec<Item>, cases: Vec<Case>, pinned: Pinned }
        #[derive(semio_framework_value_derive::FromValue)]
        struct Item { copy: u32, length: f64 }
        #[derive(semio_framework_value_derive::FromValue)]
        struct Case { priority: String, placed: Vec<u32>, unplaced: Vec<u32> }
        #[derive(semio_framework_value_derive::FromValue)]
        struct Pinned { copy: u32, distance: f64, placed: Vec<u32>, unplaced: Vec<u32> }
        let fixture: Fixture = semio_framework_pack_json::from_json_str(include_str!("../../../../../../../../../⚙️engine/📏️linear/🧪️tests/🧫️fixtures/priority.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let plan = || Nest2dLinearSnapshot { curve: vec![[0.0, 0.0], [fixture.curve_length, 0.0]], elements: fixture.elements.iter().map(|item| Nest2dLinearElement { part_id: "beam".into(), copy: item.copy, start: [0.0, 0.0], end: [item.length, 0.0], pinned_distance: None }).collect(), gap: fixture.gap, priority: Nest2dLinearPriority::Input };
        let check = |plan: Nest2dLinearSnapshot, placed: &[u32], unplaced: &[u32]| {
            let mut solve = LinearSolve::new(&plan).unwrap();
            let mut last = 0;
            while !solve.advance(1) {
                let result = solve.result();
                let prefix = result.placements.len() + result.unplaced.len();
                assert!(prefix >= last);
                let mut copies: Vec<_> = result.placements.iter().map(|p| p.instance.copy).chain(result.unplaced.iter().map(|p| p.copy)).collect();
                copies.sort();
                assert_eq!(copies, (0..prefix as u32).collect::<Vec<_>>());
                last = prefix;
            }
            assert_eq!(solve.result().placements.iter().map(|p| p.instance.copy).collect::<Vec<_>>(), placed);
            assert_eq!(solve.result().unplaced.iter().map(|p| p.copy).collect::<Vec<_>>(), unplaced);
            solve
        };
        for case in &fixture.cases {
            let mut input = plan();
            input.priority = match case.priority.as_str() { "input" => Nest2dLinearPriority::Input, "shortest" => Nest2dLinearPriority::ShortestFirst, _ => Nest2dLinearPriority::LongestFirst };
            check(input, &case.placed, &case.unplaced);
        }
        let mut input = plan(); input.priority = Nest2dLinearPriority::ShortestFirst;
        input.elements[fixture.pinned.copy as usize].pinned_distance = Some(fixture.pinned.distance);
        let solve = check(input, &fixture.pinned.placed, &fixture.pinned.unplaced);
        assert_eq!(solve.result().placements.iter().find(|p| p.instance.copy == fixture.pinned.copy).unwrap().distance, fixture.pinned.distance);
        let mut input = plan(); input.priority = Nest2dLinearPriority::ShortestFirst;
        let warm = Nest2dLinearPlacement { instance: Nest2dInstanceKey { part_id: "beam".into(), copy: 2 }, distance: 6.0, translation: [4.0, 0.0], angle: 0.0 };
        let mut fill = LinearSolve::with_warm(&input, &[warm.clone()]).unwrap();
        assert!(!fill.advance(1));
        assert_eq!(fill.display_result().placements.iter().map(|p| p.instance.copy).collect::<Vec<_>>(), vec![1, 2]);
        assert!(!fill.advance(1));
        let expected = vec![1, 2];
        assert_eq!(fill.preview_rows().filter(|row| row.visible).map(|row| row.copy).collect::<Vec<_>>(), expected);
        assert_eq!(fill.display_result().placements.iter().map(|p| p.instance.copy).collect::<Vec<_>>(), expected);
        let source = std::sync::Arc::new(fill);
        let mut capture = LinearPreviewCapture::new(source.clone());
        let mut captured = Vec::new();
        while capture.advance(|row| { if row.visible { captured.push(row.copy); } true }) == LinearPreviewCaptureStep::Row {}
        assert_eq!(captured, expected);
        let mut live = LiveLinearSolveSource::new(std::sync::Arc::new(input.clone()), source).unwrap();
        let mut live_rows = Vec::new();
        for index in 0..live.accepted_len() { let row = live.accepted_row(index).unwrap(); if row.visible { live_rows.push(row.copy); } }
        assert_eq!(live_rows, expected);
        let mut fill = LinearSolve::with_warm(&input, &[warm.clone()]).unwrap();
        while !fill.advance(1) {}
        assert_eq!(fill.result().placements.iter().find(|p| p.instance.copy == 2), Some(&warm));
        let mut cancelled = LinearSolve::new(&input).unwrap();
        assert!(!cancelled.advance(1));
        let before = cancelled.progress();
        cancelled.cancel();
        assert!(!cancelled.advance(100));
        assert_eq!(cancelled.progress(), before);
    }

}
