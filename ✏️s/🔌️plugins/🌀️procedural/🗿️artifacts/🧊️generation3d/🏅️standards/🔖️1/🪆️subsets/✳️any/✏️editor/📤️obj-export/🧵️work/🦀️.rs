//! 🧵️ Revision-bound, multi-pass OBJ work for one plain indexed preview mesh.
use super::*;
use crate::stl_export_source::{EvaluationTurn, StlEvaluationLease, StlMeshSlot};
use crate::stl_export_work::{header, paid};
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedUtf8Buffer, RetirementDemand, ValueError};
use semio_s_artifact_procedural_3d_mesh_bridge::{
    obj_cursor::{BasicObjMeshCursor, ObjCorner},
    ObjFaceVertex, ObjNormal, ObjRecord, ObjRecordMeasure, ObjRecordStream, ObjTexCoord, ObjVertex,
};

pub(super) enum ObjTurn {
    Pending,
    Fallback,
    Output(semio_s_artifact_procedural_3d_io::document_io::Generation3dDocumentEnvelope),
}
pub(super) struct ObjWork {
    lease: StlEvaluationLease,
    selector: preview_eval::DirectExportSelector,
    slot: StlMeshSlot,
    cursor: Option<BasicObjMeshCursor>,
    measure: Option<ObjRecordMeasure>,
    stream: Option<ObjRecordStream>,
    sink: Option<RetainedUtf8Buffer>,
    corner: Option<ObjCorner>,
    phase: u8,
    kind: u8,
    index: usize,
    closing: bool,
}
impl Default for ObjWork {
    fn default() -> Self {
        Self { lease: Default::default(), selector: Default::default(), slot: Default::default(), cursor: None, measure: None, stream: None, sink: None, corner: None, phase: 0, kind: 0, index: 0, closing: false }
    }
}
fn next_kind(kind: u8, cursor: &BasicObjMeshCursor) -> u8 {
    match kind {
        0 if cursor.has_uvs() => 1,
        0 | 1 if cursor.has_normals() => 2,
        0 | 1 | 2 => 3,
        _ => 4,
    }
}
fn record<T>(kind: u8, index: usize, corner: Option<ObjCorner>, cursor: &BasicObjMeshCursor, run: impl FnOnce(&ObjRecord<'_>) -> Result<T, OriginalTurnFailure>) -> Result<T, OriginalTurnFailure> {
    let corner = corner.unwrap_or(ObjCorner { position: [0.; 3], normal: None, uv: None });
    let p = corner.position;
    let n = corner.normal.unwrap_or([0.; 3]);
    let uv = corner.uv.unwrap_or([0.; 2]);
    let vertex = ObjVertex { x: p[0], y: p[1], z: p[2], w: None , color: None };
    let normal = ObjNormal { x: n[0], y: n[1], z: n[2] };
    let texcoord = ObjTexCoord { u: uv[0], v: uv[1], w: None };
    let start = index.checked_mul(3).ok_or_else(|| ValueError::invariant("OBJ face index overflow"))?;
    let mut face = std::array::from_fn(|i| {
        let v = (start + i) as u32;
        ObjFaceVertex { vertex: v, texcoord: cursor.has_uvs().then_some(v), normal: cursor.has_normals().then_some(v) }
    });
    let record = match kind {
        0 => ObjRecord::Vertex(&vertex),
        1 => ObjRecord::TexCoord(&texcoord),
        2 => ObjRecord::Normal(&normal),
        3 => ObjRecord::Object("part-0-generation3d-preview"),
        4 => ObjRecord::Triangle(&face),
        _ => return Err(ValueError::invariant("OBJ record kind is invalid").into()),
    };
    run(&record)
}
impl ObjWork {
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
                let mut d = self.selector.demand();
                d.copy_bytes += 2;
                d
            }
            1 => header(2 * size_of::<StlMeshSlot>() + 3),
            2 => header(size_of::<BasicObjMeshCursor>() + size_of::<ObjRecordMeasure>() + 2),
            3 | 7 => {
                let cursor = self.cursor.as_ref().unwrap();
                if self.phase == 7 && !self.stream.as_ref().unwrap().record_complete() {
                    self.stream.as_ref().unwrap().emit_demand(self.sink.as_ref().unwrap())?
                } else if self.kind < 3 && self.corner.is_none() {
                    let mut d = cursor.demand();
                    if cursor.complete() {
                        d.copy_bytes += 2 * size_of::<usize>() + 2;
                    }
                    d
                } else if self.kind == 4 && self.index >= cursor.corner_count() / 3 {
                    header(2)
                } else {
                    record(self.kind, self.index, self.corner, cursor, |value| {
                        let mut d = if self.phase == 3 { self.measure.as_ref().unwrap().demand(value)? } else { self.stream.as_ref().unwrap().start_demand(value)? };
                        d.copy_bytes += 2 * size_of::<usize>() + 2;
                        Ok(d)
                    })
                    .map_err(|_| ValueError::invariant("OBJ record demand refused"))?
                }
            }
            4 => {
                let mut d = self.cursor.as_ref().unwrap().demand();
                d.copy_bytes += 2;
                d
            }
            5 => header(size_of::<RetainedUtf8Buffer>() + 2),
            6 => {
                let mut d = self.sink.as_ref().unwrap().reserve_demand();
                d.copy_bytes += size_of::<ObjRecordStream>() + 2;
                d
            }
            8 => {
                let mut d = self.sink.as_ref().unwrap().take_demand()?;
                d.copy_bytes += size_of::<semio_s_artifact_procedural_3d_io::document_io::Generation3dDocumentEnvelope>() + 2;
                d
            }
            _ => header(0),
        })
    }
    pub(super) fn advance(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Generation3dPlayApp>>, owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, cx: &mut StepContext<'_>) -> Result<ObjTurn, OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() {
            return Err(ValueError::invariant("OBJ work is closing").into());
        }
        if self.phase == 0 {
            match self.lease.select(&mut self.selector, input, owner, cx)? {
                EvaluationTurn::Pending | EvaluationTurn::Ready(preview_eval::DirectExportSelection::Progress) => return Ok(ObjTurn::Pending),
                EvaluationTurn::Failed => return Err(ValueError::invariant("OBJ evaluation failed").into()),
                EvaluationTurn::Ready(preview_eval::DirectExportSelection::Fallback) => {
                    self.phase = 10;
                    cx.consume_retained(RetainedCloneProgress { copied_bytes: 2, ..Default::default() })?;
                    return Ok(ObjTurn::Fallback);
                }
                EvaluationTurn::Ready(preview_eval::DirectExportSelection::Selected) => {
                    self.phase = 1;
                    cx.consume_retained(RetainedCloneProgress { copied_bytes: 2, ..Default::default() })?;
                }
            }
            return Ok(ObjTurn::Pending);
        }
        if self.phase == 1 {
            match self.slot.step(&self.lease, &self.selector, input, owner, cx)? {
                EvaluationTurn::Failed => return Err(ValueError::invariant("OBJ evaluation failed").into()),
                _ => {}
            }
            if self.slot.finished() {
                self.phase = if self.slot.selected() { 2 } else { 10 };
                cx.consume_retained(RetainedCloneProgress { copied_bytes: 2, ..Default::default() })?;
            }
            return Ok(if self.phase == 10 { ObjTurn::Fallback } else { ObjTurn::Pending });
        }
        if self.phase == 2 {
            let d = self.demand()?;
            let turn = self.slot.with_mesh(&self.lease, input, owner, cx, |mesh, source, cx| {
                if cx.should_yield() || !cx.retained_work_can_enter(d) {
                    return Ok(None);
                }
                let cursor = BasicObjMeshCursor::new(mesh, source)?;
                cx.consume_work(1);
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() })?;
                Ok(Some(cursor))
            })?;
            match turn {
                EvaluationTurn::Pending | EvaluationTurn::Ready(None) => {}
                EvaluationTurn::Failed => return Err(ValueError::invariant("OBJ evaluation failed").into()),
                EvaluationTurn::Ready(Some(None)) => {
                    self.phase = 10;
                    return Ok(ObjTurn::Fallback);
                }
                EvaluationTurn::Ready(Some(Some(cursor))) => {
                    let count = cursor
                        .corner_count()
                        .checked_mul(1 + usize::from(cursor.has_uvs()) + usize::from(cursor.has_normals()))
                        .and_then(|n| n.checked_add(1 + cursor.corner_count() / 3))
                        .ok_or_else(|| ValueError::invariant("OBJ record count overflow"))?;
                    self.measure = Some(ObjRecordMeasure::new(count));
                    self.cursor = Some(cursor);
                    self.phase = 3;
                }
            }
            return Ok(ObjTurn::Pending);
        }
        if self.phase == 3 || self.phase == 7 {
            let d = self.demand()?;
            let phase = self.phase;
            let kind = &mut self.kind;
            let index = &mut self.index;
            let corner = &mut self.corner;
            let cursor = self.cursor.as_mut().unwrap();
            let measure = &mut self.measure;
            let stream = &mut self.stream;
            let sink = &mut self.sink;
            let next_phase = &mut self.phase;
            let turn = self.slot.with_mesh(&self.lease, input, owner, cx, |mesh, source, cx| {
                if phase == 7 && !stream.as_ref().unwrap().record_complete() {
                    let writer = stream.as_mut().unwrap();
                    let output = sink.as_mut().unwrap();
                    paid(cx, d, |effect| writer.emit(output, effect))?;
                    return Ok(());
                }
                if *kind < 3 && corner.is_none() {
                    if cursor.complete() {
                        let next = next_kind(*kind, cursor);
                        if next < 3 {
                            if paid(cx, d, |effect| {
                                cursor.rewind(mesh, source, effect).map(|mut p| {
                                    if p.copied_items != 0 {
                                        p.copied_bytes += 2 * size_of::<usize>() + 2
                                    }
                                    p
                                })
                            })? {
                                *kind = next;
                                *index = 0;
                            }
                        } else if !cx.should_yield() && cx.retained_work_can_enter(d) {
                            *kind = 3;
                            *index = 0;
                            cx.consume_work(1);
                            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() })?;
                        }
                        return Ok(());
                    }
                    paid(cx, d, |effect| cursor.step(mesh, source, corner, effect))?;
                    return Ok(());
                }
                if *kind == 4 && *index >= cursor.corner_count() / 3 {
                    if !cx.should_yield() && cx.retained_work_can_enter(d) {
                        *next_phase = if phase == 3 { 4 } else { 8 };
                        *kind = 0;
                        *index = 0;
                        cx.consume_work(1);
                        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() })?;
                    }
                    return Ok(());
                }
                let action = record(*kind, *index, *corner, cursor, |value| {
                    if phase == 3 {
                        let owner = measure.as_mut().unwrap();
                        paid(cx, d, |effect| {
                            owner.step(value, effect).map(|mut p| {
                                if p.copied_items != 0 {
                                    p.copied_bytes += 2 * size_of::<usize>() + 2
                                }
                                p
                            })
                        })
                    } else {
                        let owner = stream.as_mut().unwrap();
                        paid(cx, d, |effect| {
                            owner.start(value, effect).map(|mut p| {
                                if p.copied_items != 0 {
                                    p.copied_bytes += 2 * size_of::<usize>() + 2
                                }
                                p
                            })
                        })
                    }
                })?;
                if action {
                    if *kind < 3 {
                        *corner = None;
                        *index += 1;
                    } else if *kind == 3 {
                        *kind = 4;
                        *index = 0;
                    } else {
                        *index += 1;
                    }
                }
                Ok(())
            })?;
            if matches!(turn, EvaluationTurn::Failed) {
                return Err(ValueError::invariant("OBJ evaluation failed").into());
            }
            return Ok(ObjTurn::Pending);
        }
        if self.phase == 4 {
            let d = self.demand()?;
            let cursor = self.cursor.as_mut().unwrap();
            match self.slot.with_mesh(&self.lease, input, owner, cx, |mesh, source, cx| {
                paid(cx, d, |effect| {
                    cursor.rewind(mesh, source, effect).map(|mut p| {
                        if p.copied_items != 0 {
                            p.copied_bytes += 2
                        }
                        p
                    })
                })
            })? {
                EvaluationTurn::Ready(true) => self.phase = 5,
                EvaluationTurn::Failed => return Err(ValueError::invariant("OBJ evaluation failed").into()),
                _ => {}
            }
            return Ok(ObjTurn::Pending);
        }
        if (5..=6).contains(&self.phase) {
            let d = self.demand()?;
            let phase = &mut self.phase;
            let sink = &mut self.sink;
            let stream = &mut self.stream;
            let measure = &self.measure;
            let turn = self.slot.with_mesh(&self.lease, input, owner, cx, |_, _, cx| {
                if cx.should_yield() || !cx.retained_work_can_enter(d) {
                    return Ok(());
                }
                if *phase == 5 {
                    let bytes = measure.as_ref().unwrap().output_bytes().ok_or_else(|| ValueError::invariant("OBJ measure is incomplete"))?;
                    if bytes > 33_554_432 {
                        return Err(ValueError::invariant("OBJ output exceeds document limit").into());
                    }
                    *sink = Some(RetainedUtf8Buffer::new(bytes));
                    *phase = 6;
                    cx.consume_work(1);
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() })?;
                } else {
                    let output = sink.as_mut().unwrap();
                    if paid(cx, d, |effect| {
                        if !effect.performed(1)? {
                            return Ok(Default::default());
                        }
                        let result = output.reserve(effect.grant());
                        let actual = match &result {
                            Ok(p) => p.retained_capacity_bytes,
                            Err(e) => e.retained_progress().retained_capacity_bytes,
                        };
                        *effect.actual() = Some(actual);
                        result.map(|mut p| {
                            if p.copied_items != 0 {
                                p.copied_bytes += size_of::<ObjRecordStream>() + 2
                            }
                            p
                        })
                    })? {
                        *stream = Some(ObjRecordStream::new());
                        *phase = 7;
                    }
                }
                Ok(())
            })?;
            if matches!(turn, EvaluationTurn::Failed) {
                return Err(ValueError::invariant("OBJ evaluation failed").into());
            }
            return Ok(ObjTurn::Pending);
        }
        if self.phase == 8 {
            let d = self.demand()?;
            let sink = self.sink.as_mut().unwrap();
            let phase = &mut self.phase;
            return match self.slot.with_mesh(&self.lease, input, owner, cx, |_, _, cx| {
                if sink.len() != sink.capacity() {
                    return Err(ValueError::invariant("OBJ measured output changed").into());
                }
                let mut output = None;
                if paid(cx, d, |effect| {
                    if !effect.performed(1)? {
                        return Ok(Default::default());
                    }
                    match sink.take(effect.grant())? {
                        Some((text, mut p)) => {
                            let row = semio_s_artifact_procedural_3d_io::document_io::EXPORT_FORMATS.iter().find(|row| row.id == "obj").unwrap();
                            output = Some(semio_s_artifact_procedural_3d_io::document_io::Generation3dDocumentEnvelope::new(row, text.into_bytes()));
                            p.copied_bytes += size_of::<semio_s_artifact_procedural_3d_io::document_io::Generation3dDocumentEnvelope>() + 2;
                            Ok(p)
                        }
                        None => Ok(Default::default()),
                    }
                })? {
                    *phase = 11;
                }
                Ok(output)
            })? {
                EvaluationTurn::Pending | EvaluationTurn::Ready(None) => Ok(ObjTurn::Pending),
                EvaluationTurn::Ready(Some(output)) => Ok(ObjTurn::Output(output)),
                EvaluationTurn::Failed => Err(ValueError::invariant("OBJ evaluation failed").into()),
            };
        }
        Ok(if self.phase == 10 { ObjTurn::Fallback } else { ObjTurn::Pending })
    }
    pub(super) fn begin_close(&mut self) {
        self.closing = true;
        if let Some(sink) = self.sink.as_mut() {
            sink.begin_close();
        }
    }
    pub(super) fn terminal_is_empty(&self) -> bool {
        self.closing && self.sink.as_ref().is_none_or(RetainedUtf8Buffer::terminal_is_empty) && self.lease.terminal_is_empty()
    }
    pub(super) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(sink) = self.sink.as_ref().filter(|sink| !sink.terminal_is_empty()) {
            return sink.close_demand(body);
        }
        self.lease.close_demand(body)
    }
    pub(super) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if let Some(sink) = self.sink.as_mut().filter(|sink| !sink.terminal_is_empty()) {
            let demand = sink.close_demand(cx.retained_grant().maximum_copy_bytes)?;
            return semio_framework_job::close_original_effect_step(cx, demand, |effect| sink.close_step(effect));
        }
        self.lease.close_step(cx)
    }
}
