//! ⏱️ Resumable plane operations and boolean folds: [`SectionJob`], [`SplitJob`] and
//! [`BooleanFoldJob`] (compound cut and the three patterns). Their one-shot functions
//! ([`section_solid_by_plane`], [`split_solid_by_plane`], [`compound_cut`]) are [`drive`] over these
//! jobs, so each operation has exactly one implementation (ticket
//! `26/09/09/PROCEDURAL-3D-END-TO-END`, lane J). Every nested [`BooleanStage`] reports its units as
//! its job's own, so the boolean engine's phases stay visible through it.

use super::*;
use super::BooleanStage;
use semio_framework_3d_brep_construction::staged::{ChildLedger, Plan, Rung, StageOutput, StageProgress, StageStep, StagedOperation};

#[path = "🍃️sheets/🦀️.rs"]
mod sheets;
pub use sheets::{MemberSplitJob, SheetJob};
#[path = "🧮️set/🦀️.rs"]
mod set;
pub use set::SetJob;

// #region 🔖️HalfSpace

/// ✂️ One side of the cutting plane being intersected with the solid, one boolean unit per advance.
struct Clip {
    stage: BooleanStage,
    tool: SolidId,
    ledger: ChildLedger,
}

impl Rung for Clip {
    fn release(&mut self) -> bool {
        !self.stage.close()
    }
}

/// ✂️ What one advance of a [`Clip`] left behind.
enum Clipped {
    Working,
    Solid(SolidId),
    Empty,
}

/// 🧱 The box standing for the side of the plane `normal` points into: one face on the plane, wide and deep enough to cover `solid`.
fn half_space(body: &mut Body, solid: SolidId, origin: Pnt3, normal: Vec3, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    let bounds = solid_bounding_box(body, solid)?;
    let center = Pnt3::new(0.5 * (bounds.min.x + bounds.max.x), 0.5 * (bounds.min.y + bounds.max.y), 0.5 * (bounds.min.z + bounds.max.z));
    let diagonal = bounds.min.distance(bounds.max);
    let offset = (center - origin).dot(normal);
    let depth = diagonal + offset.abs();
    let frame = Frame3::from_normal(center - normal * offset, normal).ok_or_else(|| KernelError::InvalidInput("plane normal must be non-zero".into()))?;
    let local = make_box(body, 2.0 * diagonal, 2.0 * diagonal, depth, rec)?;
    let corner = frame.origin - frame.x * diagonal - frame.y * diagonal;
    let map = Affine3 { linear: Mat3::from_columns(frame.x, frame.y, frame.z), translation: Vec3::new(corner.x, corner.y, corner.z) };
    let placed = transform_solid(body, local, &map, rec)?;
    remove_solid_and_orphans(body, local, &HashSet::new(), rec);
    Ok(placed)
}

impl Clip {
    /// ✂️ Admits `solid ∩ side` into `plan`'s first phase; `None` when the fast paths already proved the side empty.
    fn admit(body: &mut Body, solid: SolidId, (origin, normal, tol): (Pnt3, Vec3, f64), plan: &mut Plan, rec: &mut OpRecorder) -> Result<Option<Self>, KernelError> {
        let tool = half_space(body, solid, origin, normal, rec)?;
        match BooleanStage::new(body, solid, tool, BooleanOp::Intersect, tol, rec) {
            Ok(stage) => {
                let mut ledger = ChildLedger::default();
                ledger.admit(plan, 0, &stage);
                Ok(Some(Self { stage, tool, ledger }))
            }
            Err(KernelError::Boolean(BooleanError::EmptyResult)) => {
                remove_solid_and_orphans(body, tool, &HashSet::new(), rec);
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }

    /// ⏱️ Advances the nested boolean by one unit.
    fn advance(&mut self, body: &mut Body, plan: &mut Plan, rec: &mut OpRecorder) -> Result<Clipped, KernelError> {
        let outcome = self.stage.advance(body, rec);
        self.ledger.follow(plan, 0, &self.stage);
        let clipped = match outcome {
            Ok(StageStep::Done(StageOutput::Solid(solid))) => Clipped::Solid(solid),
            Ok(_) => return Ok(Clipped::Working),
            Err(KernelError::Boolean(BooleanError::EmptyResult)) => Clipped::Empty,
            Err(error) => return Err(error),
        };
        remove_solid_and_orphans(body, self.tool, &HashSet::new(), rec);
        Ok(clipped)
    }
}

// #endregion 🔖️HalfSpace

// #region 🔖️Section

/// ✂️ Resumable [`section_solid_by_plane`]: the exact boolean of the solid with the half space in front of the plane (behind
/// it when the solid only touches the plane from behind), then one unit that keeps the faces lying on the plane — one per
/// connected material region, holes as inner loops.
pub struct SectionJob {
    solid: SolidId,
    origin: Pnt3,
    normal: Vec3,
    tol: f64,
    behind: bool,
    clip: Option<Clip>,
    clipped: Option<SolidId>,
    missed: bool,
    plan: Plan,
}

impl SectionJob {
    /// ✂️ Plans the planar section of `solid` by the plane `(origin, normal)`.
    pub fn new(body: &Body, solid: SolidId, origin: Pnt3, normal: Vec3, tol: f64) -> Result<Self, KernelError> {
        require_tol(tol)?;
        require_solid(body, solid)?;
        let normal = plane_normal(normal)?;
        let plan = Plan::new(&[("section", 2)]);
        Ok(Self { solid, origin, normal, tol, behind: false, clip: None, clipped: None, missed: false, plan })
    }

    /// ✂️ Copies the faces of `clipped` that lie on the plane and frees the rest of it.
    fn faces_on_plane(&self, body: &mut Body, clipped: SolidId, rec: &mut OpRecorder) -> Result<Vec<FaceId>, KernelError> {
        let on_plane: Vec<FaceId> = body
            .solid_faces(clipped)
            .into_iter()
            .filter(|&face| {
                matches!(body.faces.get(face).and_then(|face| body.surfaces.get(face.surface)), Some(Surface::Plane { frame })
                    if frame.z.normalized().is_some_and(|z| z.cross(self.normal).norm_sq() <= 1e-12) && (frame.origin - self.origin).dot(self.normal).abs() <= self.tol * 10.0)
            })
            .collect();
        let faces = on_plane.into_iter().map(|face| transform_face(body, face, &Affine3::IDENTITY, rec)).collect::<Result<Vec<_>, _>>()?;
        remove_solid_and_orphans(body, clipped, &HashSet::new(), rec);
        Ok(faces)
    }
}

impl StagedOperation for SectionJob {
    fn progress(&self) -> StageProgress {
        self.plan.progress()
    }

    fn notices(&self) -> Vec<semio_framework_diagnostic::notice::Notice> {
        self.missed.then(|| BooleanAdjustment::PlaneBesideSolid.notice()).into_iter().collect()
    }

    fn close(&mut self) -> bool {
        !self.clip.release()
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        self.plan.take().ok_or_else(|| KernelError::Operation("section job already finished".into()))?;
        if let Some(clipped) = self.clipped {
            let faces = self.faces_on_plane(body, clipped, rec)?;
            self.missed = faces.is_empty();
            self.plan.settle();
            return Ok(StageStep::Done(StageOutput::Faces(faces)));
        }
        let mut clipped = Clipped::Working;
        if self.clip.is_none() {
            let normal = if self.behind { -self.normal } else { self.normal };
            self.clip = Clip::admit(body, self.solid, (self.origin, normal, self.tol), &mut self.plan, rec)?;
            if self.clip.is_none() {
                clipped = Clipped::Empty;
            }
        }
        if let Some(clip) = self.clip.as_mut() {
            clipped = clip.advance(body, &mut self.plan, rec)?;
        }
        match clipped {
            Clipped::Working => {}
            Clipped::Solid(solid) => {
                self.clip = None;
                self.clipped = Some(solid);
            }
            Clipped::Empty if !self.behind => {
                self.clip = None;
                self.behind = true;
                self.plan.grow(0, 1);
            }
            Clipped::Empty => {
                self.missed = true;
                self.plan.settle();
                return Ok(StageStep::Done(StageOutput::Faces(Vec::new())));
            }
        }
        Ok(StageStep::Working)
    }
}

// #endregion 🔖️Section

// #region 🔖️Split

/// ✂️ Resumable [`split_solid_by_plane`]: the exact boolean of the solid with the half space on each side of the plane. A side
/// may hold several disjoint lumps; a plane that misses or only touches the solid leaves one side empty
/// ([`BooleanAdjustment::PlaneBesideSolid`]).
pub struct SplitJob {
    solid: SolidId,
    origin: Pnt3,
    normal: Vec3,
    tol: f64,
    clip: Option<Clip>,
    sides: Vec<Option<SolidId>>,
    plan: Plan,
}

impl SplitJob {
    /// ✂️ Plans the split of `solid` by the plane `(origin, normal)`.
    pub fn new(body: &Body, solid: SolidId, origin: Pnt3, normal: Vec3, tol: f64) -> Result<Self, KernelError> {
        require_tol(tol)?;
        require_solid(body, solid)?;
        let normal = plane_normal(normal)?;
        let plan = Plan::new(&[("split", 2)]);
        Ok(Self { solid, origin, normal, tol, clip: None, sides: Vec::new(), plan })
    }
}

impl StagedOperation for SplitJob {
    fn progress(&self) -> StageProgress {
        self.plan.progress()
    }

    fn notices(&self) -> Vec<semio_framework_diagnostic::notice::Notice> {
        match self.sides[..] {
            [positive, negative] => BooleanAdjustment::of_sides(&positive, &negative).map(BooleanAdjustment::notice).into_iter().collect(),
            _ => Vec::new(),
        }
    }

    fn close(&mut self) -> bool {
        !(self.clip.release() || self.sides.release())
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        self.plan.take().ok_or_else(|| KernelError::Operation("split job already finished".into()))?;
        if self.clip.is_none() {
            let normal = if self.sides.is_empty() { self.normal } else { -self.normal };
            self.clip = Clip::admit(body, self.solid, (self.origin, normal, self.tol), &mut self.plan, rec)?;
        }
        let side = match self.clip.as_mut() {
            None => None,
            Some(clip) => match clip.advance(body, &mut self.plan, rec)? {
                Clipped::Working => return Ok(StageStep::Working),
                Clipped::Empty => None,
                Clipped::Solid(solid) => Some(solid),
            },
        };
        self.clip = None;
        self.sides.push(side);
        let [positive, negative] = self.sides[..] else { return Ok(StageStep::Working) };
        if positive.is_none() && negative.is_none() {
            return Err(KernelError::Operation("split left neither side of the plane".into()));
        }
        self.plan.settle();
        Ok(StageStep::Done(StageOutput::Sides([positive, negative])))
    }
}

// #endregion 🔖️Split

// #region 🔖️Fold

/// 🔀 Where each fold operand comes from.
enum Operand {
    /// 🔀 An existing solid the fold must never free.
    Existing(SolidId),
    /// 🔀 A transformed copy of the fold's base solid, freed once folded in.
    Transformed(Affine3),
}

/// 🔀 Resumable fold of one boolean over a list of operands: compound cut (successive
/// [`BooleanOp::Cut`] of tools from a target) and the linear, circular and grid patterns (successive
/// [`BooleanOp::Unite`] of transformed copies of a shape). Every intermediate is a solid the fold
/// minted and nobody else can name, so it is freed as soon as the next round supersedes it; the
/// base solid and the existing operands are never touched. One unit per nested boolean unit.
pub struct BooleanFoldJob {
    base: SolidId,
    op: BooleanOp,
    tol: f64,
    operands: Vec<Operand>,
    current: SolidId,
    next_operand: usize,
    child: Option<(BooleanStage, Option<SolidId>)>,
    ledger: ChildLedger,
    plan: Plan,
}

impl BooleanFoldJob {
    /// 🔀 Plans a fold that successively cuts `tools` from `target`.
    pub fn compound_cut(body: &Body, target: SolidId, tools: &[SolidId], tol: f64) -> Result<Self, KernelError> {
        require_tol(tol)?;
        require_solid(body, target)?;
        if tools.is_empty() {
            return Err(KernelError::InvalidInput("compound_cut requires at least one tool solid".into()));
        }
        Ok(Self::fold(target, BooleanOp::Cut, tol, tools.iter().map(|&tool| Operand::Existing(tool)).collect()))
    }

    /// 🔀 Plans a fold that successively unites `shape` with its copies under `transforms`.
    pub fn pattern(body: &Body, shape: SolidId, transforms: Vec<Affine3>, tol: f64) -> Result<Self, KernelError> {
        require_tol(tol)?;
        require_solid(body, shape)?;
        Ok(Self::fold(shape, BooleanOp::Unite, tol, transforms.into_iter().map(Operand::Transformed).collect()))
    }

    fn fold(base: SolidId, op: BooleanOp, tol: f64, operands: Vec<Operand>) -> Self {
        let plan = Plan::new(&[("fold", operands.len())]);
        Self { base, op, tol, operands, current: base, next_operand: 0, child: None, ledger: ChildLedger::default(), plan }
    }
}

impl StagedOperation for BooleanFoldJob {
    fn progress(&self) -> StageProgress {
        self.plan.progress()
    }

    fn folded(&self) -> usize {
        self.next_operand
    }

    fn close(&mut self) -> bool {
        if let Some((stage, _)) = &mut self.child {
            if stage.close() {
                self.child = None;
            }
            return false;
        }
        !self.operands.release()
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        self.plan.take().ok_or_else(|| KernelError::Operation("boolean fold already finished".into()))?;
        if self.child.is_none() {
            let (operand, minted) = match &self.operands[self.next_operand] {
                Operand::Existing(solid) => (*solid, None),
                Operand::Transformed(map) => {
                    let copy = transform_solid(body, self.base, map, rec)?;
                    (copy, Some(copy))
                }
            };
            let stage = BooleanStage::new(body, self.current, operand, self.op, self.tol, rec)?;
            self.ledger = ChildLedger::default();
            self.ledger.admit(&mut self.plan, 0, &stage);
            self.child = Some((stage, minted));
        }
        let (stage, _) = self.child.as_mut().expect("operand admitted above");
        let step = stage.advance(body, rec)?;
        self.ledger.follow(&mut self.plan, 0, stage);
        let StageStep::Done(StageOutput::Solid(folded)) = step else {
            return Ok(StageStep::Working);
        };
        let (_, minted) = self.child.take().expect("operand admitted above");
        if let Some(copy) = minted {
            remove_solid_and_orphans(body, copy, &HashSet::new(), rec);
        }
        if self.current != self.base {
            remove_solid_and_orphans(body, self.current, &HashSet::new(), rec);
        }
        self.current = folded;
        self.next_operand += 1;
        if self.next_operand == self.operands.len() {
            self.plan.settle();
            return Ok(StageStep::Done(StageOutput::Solid(self.current)));
        }
        Ok(StageStep::Working)
    }
}

// #endregion 🔖️Fold
