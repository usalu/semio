//! 🧵️ Retained, revision-bound plain-mesh STL export continuation.
use super::*;
use crate::stl_export_source::{EvaluationTurn, StlEvaluationLease, StlMeshSlot};
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedUtf8Buffer, RetirementDemand, ValueError};
use semio_s_artifact_procedural_3d_mesh_bridge::{stl_cursor::BasicStlMeshCursor, StlAsciiRecordMeasure, StlAsciiRecordStream, StlTriangle};
use std::mem::size_of;

pub(super) enum StlTurn {
    Pending,
    Fallback,
    Output(semio_s_artifact_procedural_3d_io::document_io::Generation3dDocumentEnvelope),
}

pub(super) struct StlWork {
    lease: StlEvaluationLease,
    selector: preview_eval::DirectExportSelector,
    slot: StlMeshSlot,
    cursor: Option<BasicStlMeshCursor>,
    measure: Option<StlAsciiRecordMeasure>,
    stream: Option<StlAsciiRecordStream>,
    facet: Option<StlTriangle>,
    output: Option<RetainedUtf8Buffer>,
    phase: u8,
    closing: bool,
}

impl Default for StlWork {
    fn default() -> Self {
        Self { lease: Default::default(), selector: Default::default(), slot: Default::default(), cursor: None, measure: None, stream: None, facet: None, output: None, phase: 0, closing: false }
    }
}

pub(super) fn header(bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }
}
pub(super) fn paid(cx: &mut StepContext<'_>, demand: RetirementDemand, action: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError>) -> Result<bool, OriginalTurnFailure> {
    if cx.should_yield() || !cx.retained_work_can_enter(demand) {
        return Ok(false);
    }
    let Some((result, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| action(effect))? else {
        return Ok(false);
    };
    cx.consume_work(work);
    let progress = result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
    cx.consume_retained(progress)?;
    Ok(progress.copied_items != 0)
}

impl StlWork {
    pub(super) fn fallback(&self) -> bool {
        self.phase == 10
    }
    pub(super) fn with_live<T>(
        &self,
        input: &ArtifactCommandInputs<'_, EditorApp<Generation3dPlayApp>>,
        owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        cx: &mut StepContext<'_>,
        action: impl FnOnce(&mut StepContext<'_>) -> Result<T, OriginalTurnFailure>,
    ) -> Result<EvaluationTurn<T>, OriginalTurnFailure> {
        self.slot.with_mesh(&self.lease, input, owner, cx, |_, _, cx| action(cx))
    }
    pub(super) fn demand(&self) -> Result<RetirementDemand, ValueError> {
        Ok(match self.phase {
            0 if !self.lease.is_acquired() => semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage::<semio_os_flow::neural::EvalChannels>::duplicate_demand(),
            0 => {
                let mut demand = self.selector.demand();
                demand.copy_bytes += 2 * size_of::<u8>();
                demand
            }
            1 => header(2 * size_of::<StlMeshSlot>() + 1 + 2 * size_of::<u8>()),
            2 => header(size_of::<BasicStlMeshCursor>() + size_of::<StlAsciiRecordMeasure>() + 2 * size_of::<u8>()),
            3 if self.facet.is_some() => self.measure.as_ref().unwrap().demand(),
            3 if self.cursor.as_ref().unwrap().complete() => header(2 * size_of::<u8>()),
            3 => self.cursor.as_ref().unwrap().demand(),
            4 => {
                let mut demand = self.cursor.as_ref().unwrap().demand();
                demand.copy_bytes += 2 * size_of::<u8>();
                demand
            }
            5 => header(size_of::<RetainedUtf8Buffer>() + 2 * size_of::<u8>()),
            6 => {
                let mut demand = self.output.as_ref().unwrap().reserve_demand();
                demand.copy_bytes += 2 * size_of::<u8>();
                demand
            }
            7 => header(size_of::<StlAsciiRecordStream>() + size_of::<StlAsciiRecordMeasure>() + 2 * size_of::<u8>()),
            8 if self.stream.as_ref().unwrap().ready() => header(2 * size_of::<u8>()),
            8 if self.stream.as_ref().unwrap().needs_facet() && self.facet.is_some() => self.stream.as_ref().unwrap().offer_demand(),
            8 if self.stream.as_ref().unwrap().needs_facet() => self.cursor.as_ref().unwrap().demand(),
            8 => self.stream.as_ref().unwrap().demand(self.output.as_ref().unwrap())?,
            9 => {
                let mut demand = self.output.as_ref().unwrap().take_demand()?;
                demand.copy_bytes =
                    demand.copy_bytes.checked_add(size_of::<semio_s_artifact_procedural_3d_io::document_io::Generation3dDocumentEnvelope>() + 2 * size_of::<u8>()).ok_or_else(|| ValueError::invariant("STL envelope demand overflow"))?;
                demand
            }
            _ => header(0),
        })
    }

    pub(super) fn advance(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Generation3dPlayApp>>, owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, cx: &mut StepContext<'_>) -> Result<StlTurn, OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() {
            return Err(ValueError::invariant("STL work is closing").into());
        }
        if self.phase == 0 {
            match self.lease.select(&mut self.selector, input, owner, cx)? {
                EvaluationTurn::Pending | EvaluationTurn::Ready(preview_eval::DirectExportSelection::Progress) => return Ok(StlTurn::Pending),
                EvaluationTurn::Failed => return Err(ValueError::invariant("STL evaluation failed").into()),
                EvaluationTurn::Ready(preview_eval::DirectExportSelection::Fallback) => {
                    self.phase = 10;
                    cx.consume_retained(RetainedCloneProgress { copied_bytes: 2 * size_of::<u8>(), ..Default::default() })?;
                    return Ok(StlTurn::Fallback);
                }
                EvaluationTurn::Ready(preview_eval::DirectExportSelection::Selected) => {
                    self.phase = 1;
                    cx.consume_retained(RetainedCloneProgress { copied_bytes: 2 * size_of::<u8>(), ..Default::default() })?;
                }
            }
            return Ok(StlTurn::Pending);
        }
        if self.phase == 1 {
            match self.slot.step(&self.lease, &self.selector, input, owner, cx)? {
                EvaluationTurn::Pending => return Ok(StlTurn::Pending),
                EvaluationTurn::Failed => return Err(ValueError::invariant("STL evaluation failed").into()),
                EvaluationTurn::Ready(()) => {}
            }
            if self.slot.finished() {
                self.phase = if self.slot.selected() { 2 } else { 10 };
                cx.consume_retained(RetainedCloneProgress { copied_bytes: 2 * size_of::<u8>(), ..Default::default() })?;
            }
            return Ok(if self.phase == 10 { StlTurn::Fallback } else { StlTurn::Pending });
        }
        if self.phase == 2 {
            let demand = self.demand()?;
            let turn = self.slot.with_mesh(&self.lease, input, owner, cx, |mesh, source, cx| {
                if !cx.retained_work_can_enter(demand) || cx.should_yield() {
                    return Ok(None);
                }
                let selected = BasicStlMeshCursor::new(mesh, source)?;
                cx.consume_work(1);
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
                Ok(Some(selected))
            })?;
            match turn {
                EvaluationTurn::Pending | EvaluationTurn::Ready(None) => {}
                EvaluationTurn::Failed => return Err(ValueError::invariant("STL evaluation failed").into()),
                EvaluationTurn::Ready(Some(None)) => {
                    self.phase = 10;
                    return Ok(StlTurn::Fallback);
                }
                EvaluationTurn::Ready(Some(Some(cursor))) => {
                    self.measure = Some(StlAsciiRecordMeasure::new("part-0-generation3d-preview", cursor.triangle_count())?);
                    self.cursor = Some(cursor);
                    self.phase = 3;
                }
            }
            return Ok(StlTurn::Pending);
        }
        if self.phase == 3 && self.facet.is_some() {
            let measure = self.measure.as_mut().unwrap();
            let facet = &mut self.facet;
            match self.slot.with_mesh(&self.lease, input, owner, cx, |_, _, cx| {
                if paid(cx, measure.demand(), |effect| measure.step(facet.as_ref().unwrap(), effect))? {
                    *facet = None;
                }
                Ok(())
            })? {
                EvaluationTurn::Failed => return Err(ValueError::invariant("STL evaluation failed").into()),
                _ => {}
            }
            return Ok(StlTurn::Pending);
        }
        if self.phase == 3 && self.cursor.as_ref().unwrap().complete() {
            let phase = &mut self.phase;
            let demand = header(2 * size_of::<u8>());
            match self.slot.with_mesh(&self.lease, input, owner, cx, |_, _, cx| {
                if cx.should_yield() || !cx.retained_work_can_enter(demand) {
                    return Ok(());
                }
                *phase = 4;
                cx.consume_work(1);
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
                Ok(())
            })? {
                EvaluationTurn::Failed => return Err(ValueError::invariant("STL evaluation failed").into()),
                _ => {}
            }
            return Ok(StlTurn::Pending);
        }
        if self.phase == 3 || (self.phase == 8 && self.stream.as_ref().unwrap().needs_facet() && self.facet.is_none()) {
            let cursor = self.cursor.as_mut().unwrap();
            let facet = &mut self.facet;
            let demand = cursor.demand();
            match self.slot.with_mesh(&self.lease, input, owner, cx, |mesh, source, cx| paid(cx, demand, |effect| cursor.step(mesh, source, facet, effect)))? {
                EvaluationTurn::Failed => return Err(ValueError::invariant("STL evaluation failed").into()),
                _ => {}
            }
            return Ok(StlTurn::Pending);
        }
        if self.phase == 4 {
            let cursor = self.cursor.as_mut().unwrap();
            let demand = cursor.demand();
            match self.slot.with_mesh(&self.lease, input, owner, cx, |mesh, source, cx| paid(cx, demand, |effect| cursor.rewind(mesh, source, effect)))? {
                EvaluationTurn::Ready(true) => {
                    self.phase = 5;
                    cx.consume_retained(RetainedCloneProgress { copied_bytes: 2 * size_of::<u8>(), ..Default::default() })?;
                }
                EvaluationTurn::Failed => return Err(ValueError::invariant("STL evaluation failed").into()),
                _ => {}
            }
            return Ok(StlTurn::Pending);
        }
        if (5..=9).contains(&self.phase) {
            let demand = self.demand()?;
            let phase = &mut self.phase;
            let measure = &mut self.measure;
            let stream = &mut self.stream;
            let facet = &mut self.facet;
            let output = &mut self.output;
            let turn = self.slot.with_mesh(&self.lease, input, owner, cx, |_, _, cx| {
                if cx.should_yield() || !cx.retained_work_can_enter(demand) {
                    return Ok(StlTurn::Pending);
                }
                match *phase {
                    5 => {
                        let bytes = measure.as_ref().unwrap().output_bytes().ok_or_else(|| ValueError::invariant("STL measure is incomplete"))?;
                        if bytes > 33_554_432 {
                            return Err(ValueError::invariant("STL output exceeds document limit").into());
                        }
                        *output = Some(RetainedUtf8Buffer::new(bytes));
                        *phase = 6;
                        cx.consume_work(1);
                        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
                    }
                    6 => {
                        let sink = output.as_mut().unwrap();
                        if paid(cx, demand, |effect| {
                            if !effect.performed(1)? {
                                return Ok(Default::default());
                            }
                            let result = sink.reserve(effect.grant());
                            let bytes = match &result {
                                Ok(progress) => progress.retained_capacity_bytes,
                                Err(error) => error.retained_progress().retained_capacity_bytes,
                            };
                            *effect.actual() = Some(bytes);
                            result.map(|mut progress| {
                                if progress.copied_items != 0 {
                                    progress.copied_bytes += 2 * size_of::<u8>();
                                }
                                progress
                            })
                        })? {
                            *phase = 7;
                        }
                    }
                    7 => {
                        *stream = Some(measure.take().unwrap().into_stream()?);
                        *phase = 8;
                        cx.consume_work(1);
                        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
                    }
                    8 => {
                        let writer = stream.as_mut().unwrap();
                        if writer.ready() {
                            *phase = 9;
                            cx.consume_work(1);
                            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
                        } else if writer.needs_facet() {
                            paid(cx, demand, |effect| writer.offer(facet, effect))?;
                        } else {
                            let sink = output.as_mut().unwrap();
                            paid(cx, demand, |effect| writer.step(sink, effect))?;
                        }
                    }
                    9 => {
                        let sink = output.as_mut().unwrap();
                        let mut transferred = None;
                        if paid(cx, demand, |effect| {
                            if !effect.performed(1)? {
                                return Ok(Default::default());
                            }
                            match sink.take(effect.grant())? {
                                Some((text, mut progress)) => {
                                    let row = semio_s_artifact_procedural_3d_io::document_io::EXPORT_FORMATS.iter().find(|row| row.id == "stl").unwrap();
                                    transferred = Some(semio_s_artifact_procedural_3d_io::document_io::Generation3dDocumentEnvelope::new(row, text.into_bytes()));
                                    progress.copied_bytes += size_of::<semio_s_artifact_procedural_3d_io::document_io::Generation3dDocumentEnvelope>() + 2 * size_of::<u8>();
                                    Ok(progress)
                                }
                                None => Ok(Default::default()),
                            }
                        })? {
                            *phase = 11;
                            return Ok(StlTurn::Output(transferred.ok_or_else(|| ValueError::invariant("STL output transfer failed"))?));
                        }
                    }
                    _ => unreachable!(),
                }
                Ok(StlTurn::Pending)
            })?;
            return match turn {
                EvaluationTurn::Pending => Ok(StlTurn::Pending),
                EvaluationTurn::Ready(turn) => Ok(turn),
                EvaluationTurn::Failed => Err(ValueError::invariant("STL evaluation failed").into()),
            };
        }
        Ok(if self.phase == 10 { StlTurn::Fallback } else { StlTurn::Pending })
    }

    pub(super) fn begin_close(&mut self) {
        self.closing = true;
        if let Some(output) = self.output.as_mut() {
            output.begin_close();
        }
    }
    pub(super) fn terminal_is_empty(&self) -> bool {
        self.closing && self.output.as_ref().is_none_or(RetainedUtf8Buffer::terminal_is_empty) && self.lease.terminal_is_empty()
    }
    pub(super) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(output) = self.output.as_ref().filter(|output| !output.terminal_is_empty()) {
            return output.close_demand(body);
        }
        self.lease.close_demand(body)
    }
    pub(super) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if let Some(output) = self.output.as_mut().filter(|output| !output.terminal_is_empty()) {
            let demand = output.close_demand(cx.retained_grant().maximum_copy_bytes)?;
            return semio_framework_job::close_original_effect_step(cx, demand, |effect| output.close_step(effect));
        }
        self.lease.close_step(cx)
    }
}
