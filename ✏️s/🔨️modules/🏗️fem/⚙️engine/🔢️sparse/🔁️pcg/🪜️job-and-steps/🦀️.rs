//! 🪜️ PCG statistics, checkpoint and publication state, and the checkpointed job with its bounded steps.

use super::*;

// #region 🔖️Pcg
/// 📈️ Convergence outcome of a `pcg` call.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PcgStats {
    pub iterations: usize,
    pub residual_norm: f64,
    pub converged: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(tag = "kind")]
pub enum PcgStage {
    InitializeDiagonal,
    InitialSpmv,
    InitialResidual,
    InitialPrecondition,
    IterationSpmv,
    IterationUpdate,
    IterationPrecondition,
    IterationDirection,
    Complete,
    InitialPreconditionBackward,
    IterationPreconditionBackward,
}

/// 🧮️ How the residual is preconditioned: the diagonal, or one symmetric Gauss-Seidel sweep pair over the matrix rows (no extra storage,
/// two bounded row sweeps per iteration, and about a third of the iterations on elasticity matrices).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PcgPreconditioner {
    #[default]
    Jacobi,
    SymmetricGaussSeidel,
}

/// 📚️ The displacement and working scalars are stored in bounded pages.
#[derive(Default)]
pub struct PcgVector(pub(super) PagedList<f64, MOUNTED_SCALAR_SLOTS>);

impl PcgVector {
    pub(super) fn from_values(values: impl ExactSizeIterator<Item = f64>) -> Self {
        let target = values.len();
        let mut owner = PagedList::default();
        while owner.capacity() < target {
            assert!(reserve_cold_page(&mut owner, target).expect("PCG vector page").progressed);
        }
        for value in values {
            owner.push_reserved(value).expect("PCG vector reserved scalar");
        }
        Self(owner)
    }

    pub fn len(&self) -> usize { self.0.len() }

    pub fn is_empty(&self) -> bool { self.0.is_empty() }

    pub fn get(&self, index: usize) -> f64 {
        *self.0.get(index).expect("PCG scalar index")
    }

    pub fn iter(&self) -> impl Iterator<Item = &f64> {
        self.0.iter()
    }

    fn set(&mut self, index: usize, value: f64) {
        *self.0.get_mut(index).expect("PCG scalar index") = value;
    }
}
pub(super) fn matrix_close_frontier(matrix: &Csr) -> Result<Option<RetirementDemand>, ValueError> {
    if !matrix.vals.terminal_is_empty() {
        return paged_owner_retirement_demand(&matrix.vals).map(Some);
    }
    [&matrix.indices, &matrix.indptr].into_iter()
        .find(|owner| !owner.terminal_is_empty())
        .map(|owner| paged_owner_retirement_demand(owner))
        .transpose()
}
pub(super) struct PcgCheckpoint {
    pub(super) a: Csr,
    pub(super) b: PcgVector,
    pub(super) x: PcgVector,
    pub(super) tol_rel: f64,
    pub(super) max_iter: usize,
    pub(super) batch_units: usize,
    pub(super) preconditioner: PcgPreconditioner,
    pub(super) stage: PcgStage,
    pub(super) diag: PcgVector,
    pub(super) r: PcgVector,
    pub(super) z: PcgVector,
    pub(super) p: PcgVector,
    pub(super) ap: PcgVector,
    pub(super) b_norm: f64,
    pub(super) residual_norm: f64,
    pub(super) residual_sq: f64,
    pub(super) rz_old: f64,
    pub(super) rz_new: f64,
    pub(super) dot_accum: f64,
    pub(super) alpha: f64,
    pub(super) beta: f64,
    pub(super) iteration: usize,
    pub(super) cursor: usize,
    pub(super) row_cursor: usize,
    pub(super) entry_cursor: usize,
    pub(super) row_sum: f64,
    pub(super) converged: bool,
    pub(super) coarse_published: bool,
    pub(super) preview_due: bool,
    pub(super) checkpoint_due: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PcgPublicationKind {
    Checkpoint,
    Preview,
    Complete,
}

pub(super) struct PcgPublication {
    pub(super) kind: PcgPublicationKind,
    pub(super) cursor: NumericalPageCursor,
    pub(super) stream: JobPayloadStream,
    pub(super) writer: NumericalPayloadSlot,
    pub(super) complete: bool,
}

impl PcgPublication {
    pub(super) fn new(kind: PcgPublicationKind) -> Self {
        let stream = match kind {
            PcgPublicationKind::Checkpoint => JobPayloadStream::CheckpointState,
            PcgPublicationKind::Preview => JobPayloadStream::Preview,
            PcgPublicationKind::Complete => JobPayloadStream::CommitOutput,
        };
        Self { kind, cursor: NumericalPageCursor::new(), stream, writer: None, complete: false }
    }

    pub(super) fn advance(&mut self, operation: Operation, state: &PcgCheckpoint, context: &mut StepContext<'_>) -> Result<bool, ValueError> {
        let (magic, kind, fields) = match self.kind {
            PcgPublicationKind::Checkpoint => (b"FEMPCP1\0", 13, 11),
            _ => (b"FEMPCG1\0", 3, 5),
        };
        let Some(writer) = self.writer.as_deref_mut() else { return Ok(false) };
        if advance_numerical_page_header(writer, magic, kind, self.cursor, context)? { return Ok(false); }
        let complete = if self.kind == PcgPublicationKind::Checkpoint {
            match self.cursor.field {
                0 => advance_u64_values(writer, &state.checkpoint_control(operation), &mut self.cursor, context)?,
                1 => advance_paged_u32_owner(writer, &state.a.indptr, &mut self.cursor, context)?,
                2 => advance_paged_u32_owner(writer, &state.a.indices, &mut self.cursor, context)?,
                3 => advance_paged_f64_owner(writer, &state.a.vals, &mut self.cursor, context)?,
                4 => advance_paged_f64_owner(writer, &state.b.0, &mut self.cursor, context)?,
                5 => advance_paged_f64_owner(writer, &state.x.0, &mut self.cursor, context)?,
                6 => advance_paged_f64_owner(writer, &state.diag.0, &mut self.cursor, context)?,
                7 => advance_paged_f64_owner(writer, &state.r.0, &mut self.cursor, context)?,
                8 => advance_paged_f64_owner(writer, &state.z.0, &mut self.cursor, context)?,
                9 => advance_paged_f64_owner(writer, &state.p.0, &mut self.cursor, context)?,
                10 => advance_paged_f64_owner(writer, &state.ap.0, &mut self.cursor, context)?,
                _ => true,
            }
        } else if self.cursor.field == 0 {
            advance_u64_values(writer, &state.output_control(operation), &mut self.cursor, context)?
        } else {
            let values = if self.cursor.field == 2 || self.cursor.field == 3 { &state.r.0 } else { &state.x.0 };
            if !advance_owner_length(writer, values.len(), &mut self.cursor, context)? { return Ok(false); }
            if let Some(value) = values.get(self.cursor.item) {
                let value = match self.cursor.field { 3 => -*value, 4 => value.abs(), _ => *value };
                if write_numerical_entry(writer, &value.to_bits().to_le_bytes(), context)? { self.cursor.item += 1; }
                false
            } else {
                true
            }
        };
        if complete {
            if !numerical_commit_page(writer, context)? { return Ok(false); }
            self.cursor.field += 1;
            self.cursor.owner = 0;
            self.cursor.item = 0;
        }
        Ok(self.cursor.field == fields)
    }
}

impl PcgCheckpoint {
    pub(super) fn vector_close_frontier(&self, lane: u8) -> Result<Option<RetirementDemand>, ValueError> {
        [&self.b, &self.x, &self.diag, &self.r, &self.z, &self.p, &self.ap].into_iter()
            .skip(usize::from(lane.saturating_sub(1)))
            .find(|vector| !vector.0.terminal_is_empty())
            .map(|vector| paged_owner_retirement_demand(&vector.0))
            .transpose()
    }
    pub(super) fn checkpoint_control(&self, operation: Operation) -> [u64; 26] {
        [
            operation.operation.0, operation.base_revision.0, operation.generation.0, operation.seed,
            self.a.n as u64, self.tol_rel.to_bits(), self.max_iter as u64, self.batch_units as u64,
            self.stage as u64, self.b_norm.to_bits(), self.residual_norm.to_bits(), self.residual_sq.to_bits(),
            self.rz_old.to_bits(), self.rz_new.to_bits(), self.dot_accum.to_bits(), self.alpha.to_bits(),
            self.beta.to_bits(), self.iteration as u64, self.cursor as u64, self.row_cursor as u64,
            self.entry_cursor as u64, self.row_sum.to_bits(), self.converged as u64, self.coarse_published as u64,
            self.preview_due as u64, self.preconditioner as u64,
        ]
    }

    fn output_control(&self, operation: Operation) -> [u64; 10] {
        [
            operation.operation.0, operation.base_revision.0, operation.generation.0, operation.seed,
            self.a.n as u64, self.stage as u64,
            if self.converged { 2 } else if self.coarse_published { 1 } else { 0 },
            self.iteration as u64, self.residual_norm.to_bits(), self.converged as u64,
        ]
    }
}

pub struct PcgJob {
    pub(super) operation: Operation,
    pub(super) state: PcgCheckpoint,
    pub(super) close_lane: u8,
    pub(super) publication: Option<PcgPublication>,
    pub(super) publication_fault: Option<NumericalCheckpointFault>,
    pub(super) terminal_published: bool,
    pub(super) publishes: bool,
    pub(super) closing: bool,
    pub(super) desk: NumericalOutcomeDesk,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PcgVisualScalar {
    pub displacement: f64,
    pub residual: f64,
    pub reaction: f64,
    pub contour: f64,
    pub mode_estimate: f64,
}

impl PcgJob {
    pub(super) fn from_state(operation: Operation, state: PcgCheckpoint) -> Self {
        Self { operation, state, close_lane: 0, publication: None, publication_fault: None, terminal_published: false, publishes: true, closing: false, desk: NumericalOutcomeDesk::default() }
    }

    pub(super) fn step_publication(&mut self, context: &mut StepContext<'_>, kind: PcgPublicationKind) -> Result<NumericalRun, ValueError> {
        if context.should_yield() { return Ok(NumericalRun::Yield); }
        let before = context.original_work_units_spent();
        let result = self.advance_publication(context, kind);
        if context.original_work_units_spent() == before { context.consume_fuel(1); }
        result
    }

    fn advance_publication(&mut self, context: &mut StepContext<'_>, kind: PcgPublicationKind) -> Result<NumericalRun, ValueError> {
        if self.publication.is_none() {
            let copy_bytes = 2 * size_of::<Option<PcgPublication>>();
            let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
            if !semio_s_fem_payload_turns::numerical_grant_covers(context.retained_grant(), demand) { return Ok(NumericalRun::Yield); }
            self.publication = Some(PcgPublication::new(kind));
            context.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() })?;
            return Ok(NumericalRun::Yield);
        }
        let publication = self.publication.as_mut().ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "PCG publication lost its original frame"))?;
        if !publication.complete {
            if publication.writer.as_ref().is_none_or(|writer| !writer.is_initialized()) {
                numerical_open_writer(&mut publication.writer, publication.stream, context)?;
                return Ok(NumericalRun::Yield);
            }
            let Some(writer) = publication.writer.as_deref_mut() else { return Ok(NumericalRun::Fault) };
            if writer.staged_page_len().is_none() {
                numerical_begin_page(writer, context)?;
                return Ok(NumericalRun::Yield);
            }
            if publication.advance(self.operation, &self.state, context)? { publication.complete = true; }
            return Ok(NumericalRun::Yield);
        }
        if !numerical_finish_writer(&mut publication.writer, &mut self.desk.lent, context)? { return Ok(NumericalRun::Yield); }
        let kind = publication.kind;
        self.publication = None;
        let payload = self.desk.lent.take().expect("finished PCG publication retained its actual payload");
        Ok(match kind {
            PcgPublicationKind::Checkpoint => { self.state.checkpoint_due = false; self.desk.lend_checkpoint(payload, self.state.iteration as u64) }
            PcgPublicationKind::Preview => { self.state.preview_due = false; self.desk.lend_preview(payload) }
            PcgPublicationKind::Complete => { self.terminal_published = true; self.desk.lend_complete(payload) }
        })
    }

    pub fn new(operation: Operation, a: Csr, b: VecD, x: VecD, tol_rel: f64, max_iter: usize, batch_units: usize) -> Self {
        Self {
            operation,
            state: PcgCheckpoint::new(a, b, x, tol_rel, max_iter, batch_units),
            close_lane: 0,
            publication: None,
            publication_fault: None,
            terminal_published: false,
            publishes: true,
            closing: false,
            desk: NumericalOutcomeDesk::default(),
        }
    }

    pub fn solution(&self) -> (&PcgVector, PcgStats) {
        (&self.state.x, PcgStats { iterations: self.state.iteration, residual_norm: self.state.residual_norm, converged: self.state.converged })
    }

    /// 👁️ Borrows one numerical-to-visual scalar without cloning a solver vector.
    pub fn visual_scalar(&self, index: usize) -> Option<PcgVisualScalar> {
        let displacement = *self.state.x.0.get(index)?;
        let residual = *self.state.r.0.get(index)?;
        Some(PcgVisualScalar { displacement, residual, reaction: -residual, contour: displacement.abs(), mode_estimate: displacement })
    }

    /// 📈️ Exposes generation-local convergence scalars for one retained visual page.
    pub fn visual_progress(&self) -> (usize, usize, f64, f64, bool) {
        (self.state.iteration, self.state.max_iter, self.state.residual_norm, self.state.tol_rel, self.state.converged)
    }

    /// 🎼 Transfers the converged stiffness owner into the retained modal child without cloning.
    pub fn take_completed_matrix(&mut self) -> Option<Csr> {
        (self.state.stage == PcgStage::Complete).then(|| std::mem::replace(&mut self.state.a, Csr::from_owned_parts(0, Vec::new(), Vec::new(), Vec::new())))
    }

    /// 🧹️ Retires one matrix/vector scalar owner per governed close opportunity.
    pub(super) fn close_retained_step(&mut self, maximum_bytes: usize) -> (bool, usize, usize) {
        self.closing = true;
        loop {
            if self.close_lane == 0 {
                let (terminal, items, bytes) = self.state.a.close_step(maximum_bytes);
                if !terminal {
                    return (false, items, bytes);
                }
                self.close_lane = 1;
                continue;
            }
            let step = match self.close_lane {
                1 => close_paged_owner_step(&mut self.state.b.0, maximum_bytes),
                2 => close_paged_owner_step(&mut self.state.x.0, maximum_bytes),
                3 => close_paged_owner_step(&mut self.state.diag.0, maximum_bytes),
                4 => close_paged_owner_step(&mut self.state.r.0, maximum_bytes),
                5 => close_paged_owner_step(&mut self.state.z.0, maximum_bytes),
                6 => close_paged_owner_step(&mut self.state.p.0, maximum_bytes),
                7 => close_paged_owner_step(&mut self.state.ap.0, maximum_bytes),
                _ => return (true, 0, 0),
            };
            match step {
                Ok(Some((items, bytes))) => return (false, items, bytes),
                Ok(None) => self.close_lane += 1,
                Err(()) => return (false, 0, 0),
            }
        }
    }















}
// #endregion 🔖️Pcg

impl PcgCheckpoint {
    pub(super) fn new(a: Csr, b: VecD, x: VecD, tol_rel: f64, max_iter: usize, batch_units: usize) -> Self {
        assert_eq!(a.n, b.len(), "pcg rhs dimension mismatch");
        assert_eq!(a.n, x.len(), "pcg initial guess dimension mismatch");
        assert!(batch_units > 0, "pcg batch must contain work");
        let n = a.n;
        let b_norm = b.norm2().max(1e-300);
        Self {
                a,
                b: PcgVector::from_values(b.0.into_iter()),
                x: PcgVector::from_values(x.0.into_iter()),
                tol_rel,
                max_iter,
                batch_units,
                preconditioner: PcgPreconditioner::Jacobi,
                stage: PcgStage::InitializeDiagonal,
                diag: PcgVector::from_values(std::iter::repeat_n(0.0, n)),
                r: PcgVector::from_values(std::iter::repeat_n(0.0, n)),
                z: PcgVector::from_values(std::iter::repeat_n(0.0, n)),
                p: PcgVector::from_values(std::iter::repeat_n(0.0, n)),
                ap: PcgVector::from_values(std::iter::repeat_n(0.0, n)),
                b_norm,
                residual_norm: 0.0,
                residual_sq: 0.0,
                rz_old: 0.0,
                rz_new: 0.0,
                dot_accum: 0.0,
                alpha: 0.0,
                beta: 0.0,
                iteration: 0,
                cursor: 0,
                row_cursor: 0,
                entry_cursor: 0,
                row_sum: 0.0,
                converged: false,
                coarse_published: false,
                preview_due: false,
                checkpoint_due: false,
        }
    }

    pub(super) fn reset_spmv(&mut self, stage: PcgStage) {
        self.stage = stage;
        self.row_cursor = 0;
        self.entry_cursor = self.a.indptr(0).unwrap_or(0) as usize;
        self.row_sum = 0.0;
        self.dot_accum = 0.0;
    }

    pub(super) fn finish(&mut self, converged: bool) {
        self.converged = converged;
        self.stage = PcgStage::Complete;
    }

    pub(super) fn step_diagonal(&mut self, units: &mut usize, maximum_units: usize) {
        while self.row_cursor < self.a.n && *units < maximum_units {
            let row = self.row_cursor;
            let end = self.a.indptr(row + 1).expect("PCG diagonal row end") as usize;
            if self.entry_cursor < end {
                let entry = self.entry_cursor;
                if self.a.index(entry).expect("PCG diagonal column") as usize == row {
                    self.diag.set(row, self.a.value(entry).expect("PCG diagonal value"));
                }
                self.entry_cursor += 1;
            } else {
                self.row_cursor += 1;
                self.entry_cursor = self.a.indptr(self.row_cursor.min(self.a.n)).expect("PCG diagonal next row") as usize;
            }
            *units += 1;
        }
        if self.row_cursor == self.a.n {
            self.reset_spmv(PcgStage::InitialSpmv);
        }
    }

    pub(super) fn step_spmv(&mut self, units: &mut usize, maximum_units: usize, initial: bool) {
        while self.row_cursor < self.a.n && *units < maximum_units {
            let row = self.row_cursor;
            let end = self.a.indptr(row + 1).expect("PCG SpMV row end") as usize;
            if self.entry_cursor < end {
                let columns = self.a.indices.contiguous_at(self.entry_cursor).expect("PCG SpMV column run");
                let values = self.a.vals.contiguous_at(self.entry_cursor).expect("PCG SpMV value run");
                let take = columns.len().min(values.len()).min(end - self.entry_cursor).min(maximum_units - *units);
                let input = if initial { &self.x } else { &self.p };
                let mut sum = self.row_sum;
                for (column, value) in columns[..take].iter().zip(&values[..take]) {
                    sum += value * input.get(*column as usize);
                }
                self.row_sum = sum;
                self.entry_cursor += take;
                *units += take;
            } else {
                self.ap.set(row, self.row_sum);
                if !initial {
                    self.dot_accum += self.p.get(row) * self.row_sum;
                }
                self.row_sum = 0.0;
                self.row_cursor += 1;
                self.entry_cursor = self.a.indptr(self.row_cursor.min(self.a.n)).expect("PCG SpMV next row") as usize;
                *units += 1;
            }
        }
        if self.row_cursor == self.a.n {
            self.cursor = 0;
            if initial {
                self.residual_sq = 0.0;
                self.stage = PcgStage::InitialResidual;
            } else if self.dot_accum.abs() < 1e-300 {
                self.finish(false);
            } else {
                self.alpha = self.rz_old / self.dot_accum;
                self.residual_sq = 0.0;
                self.stage = PcgStage::IterationUpdate;
            }
        }
    }

    pub(super) fn step_initial_residual(&mut self, units: &mut usize, maximum_units: usize) {
        while self.cursor < self.a.n && *units < maximum_units {
            let i = self.cursor;
            let value = self.b.get(i) - self.ap.get(i);
            self.r.set(i, value);
            self.residual_sq += value * value;
            self.cursor += 1;
            *units += 1;
        }
        if self.cursor == self.a.n {
            self.residual_norm = self.residual_sq.sqrt() / self.b_norm;
            if self.residual_norm < self.tol_rel {
                self.finish(true);
            } else if self.max_iter == 0 {
                self.finish(false);
            } else {
                self.begin_precondition(PcgStage::InitialPrecondition);
            }
        }
    }

    /// 🧭️ Starts one preconditioner application: the residual dot product restarts and a Gauss-Seidel forward sweep begins at the first row.
    pub(super) fn begin_precondition(&mut self, stage: PcgStage) {
        self.cursor = 0;
        self.rz_new = 0.0;
        if self.preconditioner == PcgPreconditioner::SymmetricGaussSeidel {
            self.row_sum = 0.0;
            self.entry_cursor = self.a.indptr(0).unwrap_or(0) as usize;
        }
        self.stage = stage;
    }

    fn finish_precondition(&mut self, initial: bool) {
        self.cursor = 0;
        if initial {
            self.rz_old = self.rz_new;
            self.iteration = 1;
            self.reset_spmv(PcgStage::IterationSpmv);
        } else {
            self.beta = self.rz_new / self.rz_old;
            self.stage = PcgStage::IterationDirection;
        }
    }

    /// ➡️ Forward sweep `(D + L) y = r`: `z` holds `y`, and `ap` remembers where each row's diagonal or upper part starts for the backward sweep.
    pub(super) fn step_forward(&mut self, units: &mut usize, maximum_units: usize, initial: bool) {
        let n = self.a.n;
        while self.cursor < n && *units < maximum_units {
            let row = self.cursor;
            let end = self.a.indptr(row + 1).expect("PCG forward row end") as usize;
            let mut finished = self.entry_cursor >= end;
            if !finished {
                let columns = self.a.indices.contiguous_at(self.entry_cursor).expect("PCG forward column run");
                let values = self.a.vals.contiguous_at(self.entry_cursor).expect("PCG forward value run");
                let take = columns.len().min(values.len()).min(end - self.entry_cursor).min(maximum_units - *units);
                let mut sum = self.row_sum;
                let mut used = 0;
                for (column, value) in columns[..take].iter().zip(&values[..take]) {
                    if *column as usize >= row {
                        finished = true;
                        break;
                    }
                    sum += value * self.z.get(*column as usize);
                    used += 1;
                }
                self.row_sum = sum;
                self.entry_cursor += used;
                *units += used.max(1);
                finished |= self.entry_cursor == end;
            }
            if finished {
                let d = self.diag.get(row);
                let value = self.r.get(row) - self.row_sum;
                self.z.set(row, if d.abs() > 1e-300 { value / d } else { value });
                self.ap.set(row, self.entry_cursor as f64);
                self.row_sum = 0.0;
                self.cursor += 1;
                self.entry_cursor = self.a.indptr(self.cursor.min(n)).expect("PCG forward next row") as usize;
                if *units < maximum_units { *units += 1; }
            }
        }
        if self.cursor == n {
            self.cursor = 0;
            self.row_sum = 0.0;
            self.entry_cursor = if n == 0 { 0 } else { self.ap.get(n - 1) as usize };
            self.stage = if initial { PcgStage::InitialPreconditionBackward } else { PcgStage::IterationPreconditionBackward };
        }
    }

    /// ⬅️ Backward sweep `(D + U) z = D y`: `z_i = y_i - (sum over j > i of a_ij z_j) / a_ii`, rows visited from the last to the first.
    pub(super) fn step_backward(&mut self, units: &mut usize, maximum_units: usize, initial: bool) {
        let n = self.a.n;
        while self.cursor < n && *units < maximum_units {
            let row = n - 1 - self.cursor;
            let end = self.a.indptr(row + 1).expect("PCG backward row end") as usize;
            if self.entry_cursor < end {
                let columns = self.a.indices.contiguous_at(self.entry_cursor).expect("PCG backward column run");
                let values = self.a.vals.contiguous_at(self.entry_cursor).expect("PCG backward value run");
                let take = columns.len().min(values.len()).min(end - self.entry_cursor).min(maximum_units - *units);
                let mut sum = self.row_sum;
                for (column, value) in columns[..take].iter().zip(&values[..take]) {
                    if *column as usize > row {
                        sum += value * self.z.get(*column as usize);
                    }
                }
                self.row_sum = sum;
                self.entry_cursor += take;
                *units += take;
            } else {
                let d = self.diag.get(row);
                let value = self.z.get(row) - if d.abs() > 1e-300 { self.row_sum / d } else { self.row_sum };
                self.z.set(row, value);
                if initial {
                    self.p.set(row, value);
                }
                self.rz_new += self.r.get(row) * value;
                self.row_sum = 0.0;
                self.cursor += 1;
                self.entry_cursor = if self.cursor < n { self.ap.get(n - 1 - self.cursor) as usize } else { 0 };
                *units += 1;
            }
        }
        if self.cursor == n {
            self.finish_precondition(initial);
        }
    }

    pub(super) fn step_precondition(&mut self, units: &mut usize, maximum_units: usize, initial: bool) {
        if self.preconditioner == PcgPreconditioner::SymmetricGaussSeidel {
            return self.step_forward(units, maximum_units, initial);
        }
        while self.cursor < self.a.n && *units < maximum_units {
            let i = self.cursor;
            let d = self.diag.get(i);
            let value = if d.abs() > 1e-300 { self.r.get(i) / d } else { self.r.get(i) };
            self.z.set(i, value);
            if initial {
                self.p.set(i, value);
            }
            self.rz_new += self.r.get(i) * value;
            self.cursor += 1;
            *units += 1;
        }
        if self.cursor == self.a.n {
            self.finish_precondition(initial);
        }
    }

    pub(super) fn step_update(&mut self, units: &mut usize, maximum_units: usize) {
        while self.cursor < self.a.n && *units < maximum_units {
            let i = self.cursor;
            self.x.set(i, self.x.get(i) + self.alpha * self.p.get(i));
            self.r.set(i, self.r.get(i) - self.alpha * self.ap.get(i));
            self.residual_sq += self.r.get(i) * self.r.get(i);
            self.cursor += 1;
            *units += 1;
        }
        if self.cursor == self.a.n {
            self.residual_norm = self.residual_sq.sqrt() / self.b_norm;
            if self.residual_norm < self.tol_rel {
                self.finish(true);
            } else if self.iteration >= self.max_iter {
                self.finish(false);
            } else {
                if !self.coarse_published && self.residual_norm < self.tol_rel.max(1e-3) {
                    self.coarse_published = true;
                    self.preview_due = true;
                }
                self.begin_precondition(PcgStage::IterationPrecondition);
            }
            self.checkpoint_due = true;
        }
    }

    pub(super) fn step_direction(&mut self, units: &mut usize, maximum_units: usize) {
        while self.cursor < self.a.n && *units < maximum_units {
            let i = self.cursor;
            self.p.set(i, self.z.get(i) + self.beta * self.p.get(i));
            self.cursor += 1;
            *units += 1;
        }
        if self.cursor == self.a.n {
            self.rz_old = self.rz_new;
            self.iteration += 1;
            self.reset_spmv(PcgStage::IterationSpmv);
        }
    }

    pub(super) fn advance_one(&mut self) -> usize {
        self.advance(1)
    }

    /// 🏃️ Advances the current stage by at most `maximum_units` scalar units and reports how many it spent.
    pub(super) fn advance(&mut self, maximum_units: usize) -> usize {
        let mut units = 0;
        match self.stage {
            PcgStage::InitializeDiagonal => self.step_diagonal(&mut units, maximum_units),
            PcgStage::InitialSpmv => self.step_spmv(&mut units, maximum_units, true),
            PcgStage::InitialResidual => self.step_initial_residual(&mut units, maximum_units),
            PcgStage::InitialPrecondition => self.step_precondition(&mut units, maximum_units, true),
            PcgStage::IterationSpmv => self.step_spmv(&mut units, maximum_units, false),
            PcgStage::IterationUpdate => self.step_update(&mut units, maximum_units),
            PcgStage::IterationPrecondition => self.step_precondition(&mut units, maximum_units, false),
            PcgStage::IterationDirection => self.step_direction(&mut units, maximum_units),
            PcgStage::InitialPreconditionBackward => self.step_backward(&mut units, maximum_units, true),
            PcgStage::IterationPreconditionBackward => self.step_backward(&mut units, maximum_units, false),
            PcgStage::Complete => {}
        }
        units
    }
}
