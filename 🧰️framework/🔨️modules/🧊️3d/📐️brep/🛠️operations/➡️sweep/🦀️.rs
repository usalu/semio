//! ➡️ Extrude/revolve/loft/sweep/pipe/helical-sweep. Extrude, revolve, loft and the straight and
//! circular-arc sweeps are exact; other sweep paths and helices are sampled at stations with one ruled
//! face per profile edge between neighbours. No fan caps, no `solid_from_triangle_soup`: every lateral face is either the recognized analytic
//! surface (`Plane`/`Cylinder`/`Cone`/`Torus`/`Sphere`) for the profile-edge kinds where that stays
//! exact, or a NURBS surface built directly from the edge's own `to_nurbs()` control net (never
//! sampled/fit through 3D points except where the profiles/path genuinely differ shape — loft's
//! harmonization, or a sweep path's rotation-minimizing-frame stations). See `📓️w2c-sweeps.md` for
//! the coedge-orientation and pcurve-exactness derivations every submodule below relies on.
//!
//! Moved from `🧰️framework/🔨️modules/🧊️3d/📐️brep/➡️sweep` in ticket
//! 26/08/12/DISSOLVE-KERNELS-AND-MODULES-INTO-EVENT-SOURCED-ARTIFACTS wave PEEL. Rewritten to
//! exact analytic/NURBS sweeps (no sampling, no triangle soup) in ticket
//! 26/09/03/BREP-KERNEL-DEPENDENCY-FREE-RUNTIME wave W2-C.

#[path = "🧮️sweep-machinery/🦀️.rs"]
mod sweep_machinery;
#[path = "🐍️frame/🦀️.rs"]
mod frame;
#[path = "🥞️loft/🦀️.rs"]
mod loft;
#[path = "🌀️revolve/🦀️.rs"]
mod revolve;
#[path = "🧭️orientation/🦀️.rs"]
mod orientation;

use {semio_framework_3d_brep_construction::primitives::{make_planar_face_from_wire, planar_wire_support, PrimitiveAdjustment, PrimitiveRefusal}, semio_framework_3d_brep_representation::topology::Wire};
use semio_framework_3d_brep_construction::staged::{drive_solid, release_job, Plan, Rung, StageOutput, StageProgress, StageStep, StagedOperation};
use semio_framework_3d_brep_construction::transform::transform_face;
use semio_framework_3d_brep_representation::arena::FaceId;
use semio_framework_3d_brep_curve::Curve3;
use semio_framework_3d_brep_representation::error::KernelError;
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_vector::matrix::Affine3;
use semio_framework_3d_brep_vector::{Pnt3, Vec3};

pub use loft::{loft_profiles, loft_ring, LoftJob};
pub use orientation::turn_to_path;
pub use revolve::{revolve_face, RevolveJob};

// #region 🔖️Extrude

/// ➡️ Resumable [`extrude_face`]: one setup unit flips the profile into one cap and transform-copies
/// the other, one unit per profile coedge builds its side face, one unit closes the solid.
pub struct ExtrudeJob {
    face: FaceId,
    offset: Vec3,
    prism: Option<sweep_machinery::PrismBuilder>,
    plan: Plan,
}

impl ExtrudeJob {
    /// ➡️ Plans an extrusion of `face` along `direction` by `distance`.
    pub fn new(body: &Body, face: FaceId, direction: Vec3, distance: f64) -> Result<Self, KernelError> {
        sweep_machinery::require_positive("extrude distance", distance.abs())?;
        let dir = direction.normalized().ok_or_else(|| KernelError::InvalidInput("extrude direction is zero-length".into()))?;
        let normal = sweep_machinery::planar_outward_normal(body, face)?;
        if dir.dot(normal).abs() <= 1e-9 {
            return Err(KernelError::InvalidInput("extrude direction lies in the profile plane".into()));
        }
        let plan = Plan::new(&[("setup", 1), ("laterals", sweep_machinery::PrismBuilder::lateral_count(body, face)), ("close", 1)]);
        Ok(Self { face, offset: dir * distance, prism: None, plan })
    }
}

impl StagedOperation for ExtrudeJob {
    fn progress(&self) -> StageProgress {
        self.plan.progress()
    }

    fn close(&mut self) -> bool {
        !self.prism.release()
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        let unit = self.plan.take().ok_or_else(|| KernelError::Operation("extrude job already finished".into()))?;
        match unit.phase {
            0 => self.prism = Some(sweep_machinery::PrismBuilder::begin(body, self.face, sweep_machinery::Placement::Translate { offset: self.offset }, rec)?),
            1 => self.prism.as_mut().expect("prism begun before laterals").lateral(body, rec, unit.index)?,
            _ => {
                let prism = self.prism.take().expect("prism begun before closing").finish();
                let mut faces = vec![self.face, prism.top];
                faces.extend(prism.laterals);
                return Ok(StageStep::Done(StageOutput::Solid(sweep_machinery::finish_solid(body, faces, rec))));
            }
        }
        Ok(StageStep::Working)
    }
}

/// ➡️ Extrudes `face` along `direction` by `distance`. Every profile edge yields an exact side
/// face (`Plane` for a line, `Cylinder` for a circle whose axis is parallel to `direction`, a
/// degree-1-in-v NURBS extrusion surface for a free-form edge — see `🧮️sweep-machinery::translate_lateral`);
/// holes get their own tube faces (every loop, not just the outer one). The profile face itself
/// becomes one cap (flipped in place, recorded modified); a `transform_face` translate becomes the
/// other (recorded generated), matching the ticket's "profile as modified" history convention.
/// This is [`ExtrudeJob`] driven to completion.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn extrude_face(body: &mut Body, face: FaceId, direction: Vec3, distance: f64, rec: &mut OpRecorder) -> Result<semio_framework_3d_brep_representation::arena::SolidId, KernelError> {
    drive_solid(&mut ExtrudeJob::new(body, face, direction, distance)?, body, rec)
}

/// ➡️ Resumable [`extrude_wire`]: one unit builds the wire's planar face, then the units of the
/// [`ExtrudeJob`] over it.
pub struct ExtrudeWireJob {
    wire: Wire,
    origin: Pnt3,
    normal: Vec3,
    direction: Vec3,
    distance: f64,
    child: Option<ExtrudeJob>,
    plan: Plan,
}

impl ExtrudeWireJob {
    /// ➡️ Plans the extrusion of closed `wire` along `direction` by `distance`.
    pub fn new(body: &Body, wire: &Wire, direction: Vec3, distance: f64) -> Result<Self, KernelError> {
        let (origin, normal) = planar_wire_support(body, wire)?;
        sweep_machinery::require_positive("extrude distance", distance.abs())?;
        direction.normalized().ok_or_else(|| KernelError::InvalidInput("extrude direction is zero-length".into()))?;
        let plan = Plan::new(&[("face", 1), ("setup", 1), ("laterals", wire.members.len()), ("close", 1)]);
        Ok(Self { wire: wire.clone(), origin, normal, direction, distance, child: None, plan })
    }
}

impl StagedOperation for ExtrudeWireJob {
    fn progress(&self) -> StageProgress {
        self.plan.progress()
    }

    fn close(&mut self) -> bool {
        !(release_job(&mut self.child) || self.wire.release())
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        let unit = self.plan.take().ok_or_else(|| KernelError::Operation("extrude wire job already finished".into()))?;
        if unit.phase == 0 {
            let face = make_planar_face_from_wire(body, &self.wire, self.origin, self.normal, rec)?;
            self.child = Some(ExtrudeJob::new(body, face, self.direction, self.distance)?);
            return Ok(StageStep::Working);
        }
        self.child.as_mut().expect("face built before extruding").advance(body, rec)
    }
}

/// ➡️ Extrudes a closed wire directly (builds its planar face via [`make_planar_face_from_wire`],
/// then [`extrude_face`]). An open wire's shell-only (no-cap) extrusion is not yet implemented in
/// this pass (documented gap, see `📓️w2c-sweeps.md`).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn extrude_wire(body: &mut Body, wire: &Wire, direction: Vec3, distance: f64, rec: &mut OpRecorder) -> Result<semio_framework_3d_brep_representation::arena::SolidId, KernelError> {
    drive_solid(&mut ExtrudeWireJob::new(body, wire, direction, distance)?, body, rec)
}

/// ➡️ The open shell the edge chain `wire` sweeps along `vector`, exact over lines, arcs and B-splines.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn extrude_wire_sheet(body: &mut Body, wire: &Wire, vector: Vec3, rec: &mut OpRecorder) -> Result<semio_framework_3d_brep_representation::arena::ShellId, KernelError> {
    sweep_machinery::extrude_edges(body, &wire.members, vector, rec)
}

// #endregion 🔖️Extrude

// #region 🔖️Sweep

/// ➡️ Where a [`StationSweepJob`]'s frames come from.
enum StationSource {
    /// ➡️ The sampled stations of a path wire, optionally re-pointed at a guide wire.
    Path { wire: Wire, guide: Option<Wire> },
    /// ➡️ The closed-form stations of a helix about `(axis_origin, axis)`.
    Helix { axis_origin: Pnt3, axis: Vec3, radius: f64, pitch: f64, turns: f64, steps: usize },
}

/// ➡️ Phase indices of a [`StationSweepJob`] plan.
const PATH: usize = 0;
const FRAMES: usize = 1;
const GUIDE: usize = 2;
const ALIGN: usize = 3;
const SEGMENTS: usize = 4;

/// ➡️ The most stations a helical sweep samples.
const MAXIMUM_HELIX_STATIONS: usize = 24_000;

impl Rung for StationSource {
    fn release(&mut self) -> bool {
        match self {
            Self::Path { wire, guide } => wire.release() || guide.release(),
            Self::Helix { .. } => false,
        }
    }
}

/// ➡️ Resumable general sweep: the profile is carried along a chain of rotation-minimizing
/// stations, one prism segment per station pair (`🧮️sweep-machinery::PrismBuilder` under
/// `Placement::General`). Units are one path edge sampled, the frame propagation, one guide
/// re-pointing per frame, the profile alignment, then per segment one setup unit and one unit per
/// profile coedge, and a closing unit. The number of stations is only known once the path is
/// sampled, so the segment phase grows when the frames exist.
pub struct StationSweepJob {
    profile: FaceId,
    source: StationSource,
    lateral_count: usize,
    stations: Vec<frame::Station>,
    previous: Option<Pnt3>,
    rmf: Vec<frame::RmfFrame>,
    frames: Vec<semio_framework_3d_brep_vector::matrix::Frame3>,
    aligned: Option<FaceId>,
    bottom: Option<FaceId>,
    prism: Option<sweep_machinery::PrismBuilder>,
    laterals: Vec<FaceId>,
    plan: Plan,
}

impl StationSweepJob {
    fn planar_profile_frame(body: &Body, profile: FaceId, label: &str) -> Result<semio_framework_3d_brep_vector::matrix::Frame3, KernelError> {
        let f = body.faces.get(profile).ok_or_else(|| KernelError::MissingEntity("profile".into()))?;
        match body.surfaces.get(f.surface) {
            Some(Surface::Plane { frame }) => Ok(*frame),
            _ => Err(KernelError::InvalidInput(format!("{label} profile face must be planar"))),
        }
    }

    /// ➡️ Plans a sweep of `profile` along `path` (honouring `guide`) over sampled stations.
    fn along_path(body: &Body, profile: FaceId, path: &Wire, guide: Option<&Wire>) -> Result<Self, KernelError> {
        Self::planar_profile_frame(body, profile, "sweep")?;
        let lateral_count = sweep_machinery::PrismBuilder::lateral_count(body, profile);
        let plan = Plan::new(&[("path", path.members.len()), ("frames", 1), ("guide", 0), ("align", 1), ("segments", 0), ("close", 1)]);
        Ok(Self { profile, source: StationSource::Path { wire: path.clone(), guide: guide.cloned() }, lateral_count, stations: Vec::new(), previous: None, rmf: Vec::new(), frames: Vec::new(), aligned: None, bottom: None, prism: None, laterals: Vec::new(), plan })
    }

    /// ➡️ Plans a helical sweep of `profile` about `(axis_origin, axis_dir)`: an analytic helix
    /// parametrized directly (point/tangent closed-form, no `Curve3` needed), sampled at `24`
    /// stations per turn.
    fn helical(body: &Body, profile: FaceId, (axis_origin, axis_dir): (Pnt3, Vec3), radius: f64, pitch: f64, turns: f64) -> Result<Self, KernelError> {
        sweep_machinery::require_positive("helical radius", radius)?;
        if !turns.is_finite() || turns.abs() <= 1e-12 || !pitch.is_finite() {
            return Err(KernelError::InvalidInput("helical turns must be non-zero".into()));
        }
        if turns.abs() * 24.0 > MAXIMUM_HELIX_STATIONS as f64 {
            return Err(PrimitiveRefusal::SweepTooLong.into());
        }
        let axis = axis_dir.normalized().ok_or_else(|| KernelError::InvalidInput("helical axis is zero-length".into()))?;
        Self::planar_profile_frame(body, profile, "helical_sweep")?;
        let steps = ((turns.abs() * 24.0).ceil() as usize).max(2);
        let lateral_count = sweep_machinery::PrismBuilder::lateral_count(body, profile);
        let plan = Plan::new(&[("path", 0), ("frames", 1), ("guide", 0), ("align", 1), ("segments", steps * (1 + lateral_count)), ("close", 1)]);
        Ok(Self { profile, source: StationSource::Helix { axis_origin, axis, radius, pitch, turns, steps }, lateral_count, stations: Vec::new(), previous: None, rmf: Vec::new(), frames: Vec::new(), aligned: None, bottom: None, prism: None, laterals: Vec::new(), plan })
    }

    /// ➡️ Units per prism segment: its setup plus one per profile coedge.
    fn segment_units(&self) -> usize {
        1 + self.lateral_count
    }
}

impl StagedOperation for StationSweepJob {
    fn progress(&self) -> StageProgress {
        self.plan.progress()
    }

    fn close(&mut self) -> bool {
        !(self.source.release() || self.stations.release() || self.rmf.release() || self.frames.release() || self.prism.release() || self.laterals.release())
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        let unit = self.plan.take().ok_or_else(|| KernelError::Operation("sweep job already finished".into()))?;
        match unit.phase {
            PATH => {
                let StationSource::Path { wire, .. } = &self.source else { return Err(KernelError::Operation("sweep: a helix plans no path units".into())) };
                frame::sample_path_edge(body, wire, unit.index, (4, 32), &mut self.previous, &mut self.stations)?;
            }
            FRAMES => {
                match &self.source {
                    StationSource::Path { guide, .. } => {
                        if self.stations.len() < 2 {
                            return Err(KernelError::InvalidInput("sweep path needs at least two distinct stations".into()));
                        }
                        let r0 = self.stations[0].tangent.any_orthogonal();
                        self.rmf = frame::propagate_rmf(&self.stations, r0);
                        let segments = self.rmf.len() - 1;
                        self.plan.grow(SEGMENTS, segments * self.segment_units());
                        if guide.is_some() {
                            self.plan.grow(GUIDE, self.rmf.len());
                        } else {
                            self.frames = self.rmf.iter().map(frame::RmfFrame::frame3).collect();
                        }
                    }
                    StationSource::Helix { axis_origin, axis, radius, pitch, turns, steps } => {
                        let x0 = axis.any_orthogonal();
                        let y0 = axis.cross(x0);
                        let mut stations = Vec::with_capacity(steps + 1);
                        for i in 0..=*steps {
                            let s = i as f64 / *steps as f64;
                            let total_angle = turns * std::f64::consts::TAU;
                            let angle = total_angle * s;
                            let along = pitch * turns * s;
                            let point = *axis_origin + x0 * (radius * angle.cos()) + y0 * (radius * angle.sin()) + *axis * along;
                            let raw_tangent = x0 * (-radius * angle.sin() * total_angle) + y0 * (radius * angle.cos() * total_angle) + *axis * (pitch * turns);
                            let tangent = raw_tangent.normalized().unwrap_or(*axis);
                            stations.push(frame::Station { point, tangent });
                        }
                        self.frames = frame::stations_to_frames(&stations);
                    }
                }
            }
            GUIDE => {
                let StationSource::Path { guide: Some(guide), .. } = &self.source else { return Err(KernelError::Operation("sweep: an unguided sweep plans no guide units".into())) };
                let guide_edges: Vec<_> = guide.members.iter().map(|&(e, _)| e).collect();
                self.frames.push(frame::guide_frame(body, &guide_edges, &self.rmf[unit.index])?);
            }
            ALIGN => {
                let profile_frame = Self::planar_profile_frame(body, self.profile, "sweep")?;
                let align = match self.source {
                    StationSource::Path { guide: None, .. } => Affine3::IDENTITY,
                    _ => sweep_machinery::frame_to_affine(&self.frames[0]).compose(&sweep_machinery::frame_to_affine(&profile_frame).inverse().ok_or_else(|| KernelError::Operation("sweep: singular profile placement".into()))?),
                };
                let profile_label = body.faces.get(self.profile).unwrap().label;
                let aligned = transform_face(body, self.profile, &align, rec)?;
                sweep_machinery::rationalize_conics(body, aligned)?;
                rec.record_deleted(profile_label);
                self.aligned = Some(aligned);
                self.bottom = Some(aligned);
            }
            SEGMENTS => {
                let (segment, within) = (unit.index / self.segment_units(), unit.index % self.segment_units());
                if within == 0 {
                    let label = match self.source {
                        StationSource::Path { .. } => "sweep",
                        StationSource::Helix { .. } => "helical_sweep",
                    };
                    let map = sweep_machinery::frame_to_affine(&self.frames[segment + 1]).compose(&sweep_machinery::frame_to_affine(&self.frames[segment]).inverse().ok_or_else(|| KernelError::Operation(format!("{label}: singular station placement")))?);
                    self.prism = Some(sweep_machinery::PrismBuilder::begin(body, self.bottom.expect("profile aligned before segments"), sweep_machinery::Placement::General { map }, rec)?);
                } else {
                    self.prism.as_mut().expect("segment begun before laterals").lateral(body, rec, within - 1)?;
                }
                if within == self.lateral_count {
                    let prism = self.prism.take().expect("segment begun before finishing").finish();
                    self.laterals.extend(prism.laterals);
                    if segment + 1 != self.frames.len() - 1 {
                        let label = body.faces.get(prism.top).unwrap().label;
                        rec.record_deleted(label);
                    }
                    self.bottom = Some(prism.top);
                }
            }
            _ => {
                let mut faces = vec![self.aligned.expect("profile aligned"), self.bottom.expect("segments built")];
                faces.extend(std::mem::take(&mut self.laterals));
                return Ok(StageStep::Done(StageOutput::Solid(sweep_machinery::finish_solid(body, faces, rec))));
            }
        }
        Ok(StageStep::Working)
    }
}

/// ➡️ The sweep of a profile whose plane holds the path's start tangent: one unit turns the profile perpendicular to
/// the path about its area centroid and slides it along the tangent into the plane through the path start (a profile
/// centred on the start therefore stays there); the remaining units are the sweep of the turned profile.
pub struct TurnedSweepJob {
    profile: FaceId,
    path: Wire,
    align: Affine3,
    sweep: Option<Box<SweepJob>>,
}

impl TurnedSweepJob {
    fn close(&mut self) -> bool {
        !(release_job(&mut self.sweep) || self.path.release())
    }
    fn progress(&self) -> StageProgress {
        self.sweep.as_ref().map_or(StageProgress { done: 0, total: 1, phase: "turn", detail: None }, |sweep| {
            let progress = sweep.progress();
            StageProgress { done: progress.done + 1, total: progress.total + 1, ..progress }
        })
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        if let Some(sweep) = &mut self.sweep {
            return sweep.advance(body, rec);
        }
        let label = body.faces.get(self.profile).ok_or_else(|| KernelError::MissingEntity("profile".into()))?.label;
        let turned = transform_face(body, self.profile, &self.align, rec)?;
        rec.record_deleted(label);
        self.sweep = Some(Box::new(SweepJob::pipe(body, turned, &self.path, None)?));
        Ok(StageStep::Working)
    }
}

/// ➡️ Resumable pipe/sweep/helical sweep. Without a guide the profile is swept from where it lies: the
/// path supplies the motion relative to its start, so its own position is irrelevant; only a profile whose plane holds
/// the path's start tangent is turned first ([`TurnedSweepJob`]). With a guide the
/// profile's plane coordinates become section coordinates at the path start, `x` toward the guide. A
/// helical sweep places the profile's frame at the helix start. A single straight-line path delegates to [`ExtrudeJob`]
/// (exact `Cylinder`/`Plane` fast paths); a single circular-arc path (no guide) delegates to
/// [`revolve::RevolveJob`] (exact `Torus`/`Cylinder`/`Cone` fast paths, a circle profile along a
/// circular path is an exact torus segment); any other path is a [`StationSweepJob`].
pub enum SweepJob {
    Extrude(ExtrudeJob),
    Revolve(RevolveJob),
    Stations(Box<StationSweepJob>),
    Turned(Box<TurnedSweepJob>),
}

impl SweepJob {
    /// ➡️ Plans a sweep of `profile` along `path`, honouring `guide` if present (per-station
    /// `x`-axis points at the guide's closest point). Circle/ellipse profile edges become exact
    /// rational B-spline edges on the general path.
    pub fn pipe(body: &Body, profile: FaceId, path: &Wire, guide: Option<&Wire>) -> Result<Self, KernelError> {
        if path.members.is_empty() {
            return Err(KernelError::InvalidInput("sweep path is empty".into()));
        }
        if guide.is_none() {
            if let Some(align) = orientation::turn_to_path(body, profile, path)? {
                return Ok(Self::Turned(Box::new(TurnedSweepJob { profile, path: path.clone(), align, sweep: None })));
            }
        }
        if guide.is_none() && path.members.len() == 1 {
            let (edge_id, forward) = path.members[0];
            let edge = body.edges.get(edge_id).ok_or_else(|| KernelError::MissingEntity("path edge".into()))?;
            let curve = body.curves3.get(edge.curve).ok_or_else(|| KernelError::MissingEntity("path curve".into()))?.clone();
            let range = edge.range;
            match curve {
                Curve3::Line { origin, dir } => {
                    let p0 = origin + dir * range.0;
                    let p1 = origin + dir * range.1;
                    let (from, to) = if forward { (p0, p1) } else { (p1, p0) };
                    let v = to - from;
                    let len = v.norm();
                    if len > 1e-12 {
                        let d = v.normalized().unwrap();
                        return Ok(Self::Extrude(ExtrudeJob::new(body, profile, d, len)?));
                    }
                }
                Curve3::Circle { frame, .. } => {
                    let angle = if forward { range.1 - range.0 } else { range.0 - range.1 };
                    return Ok(Self::Revolve(RevolveJob::new(body, profile, frame.origin, frame.z, angle)?));
                }
                _ => {}
            }
        }
        Ok(Self::Stations(Box::new(StationSweepJob::along_path(body, profile, path, guide)?)))
    }

    /// 🔧️ What this sweep changes about its input so that it has a result.
    pub fn adjustment(&self) -> Option<PrimitiveAdjustment> {
        matches!(self, Self::Turned(_)).then_some(PrimitiveAdjustment::ProfileTurnedToPath)
    }

    /// ➡️ Plans a helical sweep of `profile` about `(axis_origin, axis_dir)`.
    pub fn helical(body: &Body, profile: FaceId, axis: (Pnt3, Vec3), radius: f64, pitch: f64, turns: f64) -> Result<Self, KernelError> {
        Ok(Self::Stations(Box::new(StationSweepJob::helical(body, profile, axis, radius, pitch, turns)?)))
    }
}

impl StagedOperation for SweepJob {
    fn progress(&self) -> StageProgress {
        match self {
            Self::Extrude(job) => job.progress(),
            Self::Revolve(job) => job.progress(),
            Self::Stations(job) => job.progress(),
            Self::Turned(job) => job.progress(),
        }
    }

    fn close(&mut self) -> bool {
        match self {
            Self::Extrude(job) => job.close(),
            Self::Revolve(job) => job.close(),
            Self::Stations(job) => job.close(),
            Self::Turned(job) => job.close(),
        }
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        match self {
            Self::Extrude(job) => job.advance(body, rec),
            Self::Revolve(job) => job.advance(body, rec),
            Self::Stations(job) => job.advance(body, rec),
            Self::Turned(job) => job.advance(body, rec),
        }
    }
}

/// ➡️ Sweeps `profile` along `path`, honouring `guide` if present — [`SweepJob::pipe`] driven to
/// completion.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn pipe(body: &mut Body, profile: FaceId, path: &Wire, guide: Option<&Wire>, rec: &mut OpRecorder) -> Result<semio_framework_3d_brep_representation::arena::SolidId, KernelError> {
    drive_solid(&mut SweepJob::pipe(body, profile, path, guide)?, body, rec)
}

/// ➡️ Sweeps `profile` along `path` with no guide — [`pipe`] with `guide = None`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn sweep_along_path(body: &mut Body, profile: FaceId, path: &Wire, rec: &mut OpRecorder) -> Result<semio_framework_3d_brep_representation::arena::SolidId, KernelError> {
    pipe(body, profile, path, None, rec)
}

/// ➡️ Helical sweep of `profile` about `(axis_origin, axis_dir)` — [`SweepJob::helical`] driven to
/// completion.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn helical_sweep(body: &mut Body, profile: FaceId, axis: (Pnt3, Vec3), radius: f64, pitch: f64, turns: f64, rec: &mut OpRecorder) -> Result<semio_framework_3d_brep_representation::arena::SolidId, KernelError> {
    drive_solid(&mut SweepJob::helical(body, profile, axis, radius, pitch, turns)?, body, rec)
}

// #endregion 🔖️Sweep

#[cfg(test)]
pub(crate) use semio_framework_3d_testing_support as test_support;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
