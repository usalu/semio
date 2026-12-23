//! 🧮️ The kernel's own operations inside the retained job: one counted kernel unit per step (input copy, planning,
//! algorithm and publication each in units of their own), the same adjustments and notices as the direct operator, and
//! receipts that state what the allocator recorded.

use neural_engine::{with_notices, Atom, Dictionary, EvalError, Value};
use semio_framework_3d_brep_engine::{Brep, BrepOperation, BrepStagedOperation, BrepStagedStep, GeometryHandle, PolygonFacePublication};
use semio_framework_trace::observe_heap_allocations_on_this_thread;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress as Progress, RetainedCloneStep as Step, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_s_spatial_kernel_semio_session::{geometry_dict, map_kernel_error, read_channel_number, read_geometry, read_geometry_list, read_geometry_list_or_empty, read_number_list_or_empty, read_point_list, read_xyz, Session};

use super::{cuts, GeometryOperation};

/// 📏️ The least one kernel unit is quoted at: a host that grants a mebibyte still advances a small solid.
const UNIT_BYTES_FLOOR: usize = 1 << 20;

/// 🧢️ The most a unit is quoted at, so a large solid never asks for more than a host issues; the unit may use the whole grant.
const UNIT_BYTES_CEILING: usize = 1 << 24;

/// 📐️ How far a unit's quote grows with the bytes the operation already holds: one unit may rebuild a table over the whole
/// working copy, so the quote follows its size instead of capping it.
const UNIT_BYTES_PER_HELD_BYTE: usize = 4;

/// 🪨️ The most arena slots one step copies.
const COPY_SLOTS: usize = 64;

/// 🧮️ A kernel operation in flight, after the certified construction that could not express it.
#[derive(Default)]
pub(super) struct KernelRun {
    abandoned: Option<PolygonFacePublication>,
    job: Option<Box<BrepStagedOperation>>,
    held: usize,
    peak: usize,
}

impl KernelRun {
    /// 🧹️ Starts over after `face`, whose unpublished topology is retired first.
    pub(super) fn after(face: PolygonFacePublication) -> Self {
        Self { abandoned: Some(face), ..Self::default() }
    }

    pub(super) fn terminal_is_empty(&self) -> bool {
        self.abandoned.is_none() && self.job.is_none()
    }

    /// 🎟️ Quotes the next unit.
    pub(super) fn demand(&self, session: &Session) -> Result<RetirementDemand, ValueError> {
        if let Some(face) = &self.abandoned { return session.polygon_face_close_demand(face); }
        let capacity_bytes = self.held.saturating_mul(UNIT_BYTES_PER_HELD_BYTE).clamp(UNIT_BYTES_FLOOR, UNIT_BYTES_CEILING);
        Ok(RetirementDemand { capacity_bytes, release_bytes: capacity_bytes.saturating_add(self.peak), depth: 1, ..Default::default() })
    }

    /// 🎟️ Quotes the release of an unfinished operation.
    pub(super) fn close_demand(&self, session: &Session) -> Result<RetirementDemand, ValueError> {
        if let Some(face) = &self.abandoned { return session.polygon_face_close_demand(face); }
        Ok(RetirementDemand { release_bytes: UNIT_BYTES_FLOOR.saturating_add(self.peak), depth: 1, ..Default::default() })
    }

    /// ♻️ Releases the retired face, or an unfinished operation and its publication hold; the receipt states every byte.
    pub(super) fn close(&mut self, session: &Session, effect: &mut RetainedAllocationEffect<'_>) -> Result<Step, ValueError> {
        if self.abandoned.is_some() { return self.close_abandoned(session, effect).map(Step::Progress); }
        let demand = self.close_demand(session)?;
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(Step::Progress(Progress::default())); }
        let job = &mut self.job;
        let (closed, heap) = observe_heap_allocations_on_this_thread(|| {
            if let (Some(running), false) = (job.as_mut(), session.is_closed()) { session.close_staged_operation(running)?; }
            *job = None;
            Ok::<_, ValueError>(())
        });
        closed?;
        self.held = 0;
        self.peak = 0;
        Ok(Step::Progress(Progress { copied_items: 1, retained_capacity_bytes: heap.requested_bytes, released_bytes: heap.released_bytes, ..Default::default() }))
    }

    fn close_abandoned(&mut self, session: &Session, effect: &mut RetainedAllocationEffect<'_>) -> Result<Progress, ValueError> {
        let Some(face) = self.abandoned.as_mut() else { return Ok(Progress::default()); };
        let step = session.close_polygon_face(face, effect)?;
        if face.terminal_is_empty() { self.abandoned = None; }
        Ok(step.progress())
    }
}

/// ⏱️ Runs one kernel unit; the output once the operation is published, and the phase it reached.
pub(super) fn step(run: &mut KernelRun, kind: GeometryOperation, session: &Session, input: &Dictionary, effect: &mut RetainedAllocationEffect<'_>) -> Result<(Option<Dictionary>, Progress, Option<&'static str>), ValueError> {
    let grant = effect.grant();
    let demand = run.demand(session)?;
    if grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand) { return Ok((None, Progress::default(), None)); }
    if run.abandoned.is_some() { return run.close_abandoned(session, effect).map(|receipt| (None, receipt, None)); }
    if !effect.performed(1)? { return Ok((None, Progress::default(), None)); }
    let (result, heap) = observe_heap_allocations_on_this_thread(|| {
        unit(session, kind, input, &mut run.job).map_err(|error| ValueError::new(ValueRefusalKind::InvalidValue, error.to_string()))
    });
    run.held = run.held.saturating_add(heap.requested_bytes).saturating_sub(heap.released_bytes);
    run.peak = run.peak.max(run.held);
    let receipt = Progress { copied_items: 1, copied_bytes: 0, retained_capacity_bytes: heap.requested_bytes, released_bytes: heap.released_bytes };
    match result {
        Ok((output, phase)) => Ok((output, receipt, Some(phase))),
        Err(error) => Err(error.with_retained_progress(receipt)),
    }
}

fn unit(session: &Session, kind: GeometryOperation, input: &Dictionary, job: &mut Option<Box<BrepStagedOperation>>) -> Result<(Option<Dictionary>, &'static str), EvalError> {
    let Some(running) = job.as_mut() else {
        let admitted = session.with_kernel_read(|kernel| {
            if matches!(kind, GeometryOperation::PlanarFacePoints) { return Ok(kernel.staged_planar_face_sync(&read_point_list(input, "points")?)); }
            kernel.staged_operation_sync(operation(kind, input)?).map_err(|error| map_kernel_error(&error))
        })?;
        *job = Some(Box::new(admitted));
        return Ok((None, "kernel-admission"));
    };
    match session.step_staged_operation(running, COPY_SLOTS)? {
        BrepStagedStep::Working(phase) => Ok((None, phase)),
        BrepStagedStep::Ready(handles) => {
            let channels: &[&str] = match kind {
                GeometryOperation::PlanarFacePoints => &["face"],
                GeometryOperation::Split => &["positive", "negative"],
                _ => &["solid"],
            };
            let output = session.with_kernel_read(|kernel| match kind {
                GeometryOperation::Section => cuts::section_output(kernel, &handles),
                _ => published(kernel, channels, &handles),
            })?;
            let output = with_notices(output, running.notices());
            *job = None;
            Ok((Some(output), "kernel-ready"))
        }
    }
}

/// 📤️ The direct operator's output for the published geometry.
fn published(kernel: &Brep, channels: &[&str], handles: &[GeometryHandle]) -> Result<Dictionary, EvalError> {
    if handles.len() < channels.len() {
        return Err(EvalError::InvalidInput("the operation produced no result / die Operation ergab kein Ergebnis".into()));
    }
    channels.iter().zip(handles).try_fold(Dictionary::new(), |output, (channel, handle)| Ok(output.insert(*channel, Value::Dictionary(geometry_dict(kernel, handle)?))))
}

/// 🔗️ Whether the input asks for the tangent chain of its selection.
fn tangent_chain(input: &Dictionary) -> Result<bool, EvalError> {
    let Some(value) = input.get("tangentChain") else { return Ok(false) };
    let atom = value.as_atom().or_else(|| value.as_dictionary().and_then(|dictionary| dictionary.get("value")).and_then(Value::as_atom));
    atom.and_then(Atom::as_bool).ok_or_else(|| EvalError::InvalidInput("tangentChain expects a boolean".into()))
}

/// 🧭️ The request the direct operator makes of the same input.
fn operation(kind: GeometryOperation, input: &Dictionary) -> Result<BrepOperation, EvalError> {
    if let Some(operation) = cuts::operation(kind, input)? {
        return Ok(operation);
    }
    let shape = read_geometry(input, "geometry")?;
    Ok(match kind {
        GeometryOperation::FilletAll => BrepOperation::Fillet { shape, radius: read_channel_number(input, "radius")? },
        GeometryOperation::ChamferAll => BrepOperation::Chamfer { shape, distance: read_channel_number(input, "distance")? },
        GeometryOperation::FilletEdges => BrepOperation::FilletEdges { shape, edges: read_geometry_list(input, "edges")?, radius: read_channel_number(input, "radius")?, tangent_chain: tangent_chain(input)?, radii: read_number_list_or_empty(input, "radii")? },
        GeometryOperation::ChamferEdges => BrepOperation::ChamferEdges { shape, edges: read_geometry_list(input, "edges")?, distance: read_channel_number(input, "distance")?, tangent_chain: tangent_chain(input)? },
        GeometryOperation::Shell => BrepOperation::Shell { shape, thickness: read_channel_number(input, "thickness")?, open_faces: read_geometry_list_or_empty(input, "openFaces")? },
        GeometryOperation::OffsetSolid => BrepOperation::OffsetSolid { shape, distance: read_channel_number(input, "distance")? },
        GeometryOperation::Draft => BrepOperation::Draft {
            shape,
            faces: read_geometry_list(input, "faces")?,
            pull_direction: read_xyz(input, "pullDirection")?,
            neutral_point: read_xyz(input, "neutralPoint")?,
            angle: read_channel_number(input, "angle")?,
        },
        _ => return Err(EvalError::InvalidInput("this operator has no kernel operation / dieser Operator hat keine Kerneloperation".into())),
    })
}
