//! 🍃️ Sheets (open faces and shells) trimmed by a solid or split by a plane, and compounds split member by member. A sheet
//! trim is the boolean engine's imprint and classification run on the sheet's faces alone; its pieces stay open.

use super::*;
use semio_framework_3d_brep_construction::staged::{release_job, Piece};

/// 🍃️ Resumable trim or split of a sheet. A trim has one round, a split two with the same half space: the part on the
/// normal's side (it takes what lies in the plane), then the part behind it. One unit per nested boolean unit.
pub struct SheetJob {
    sheet: SolidId,
    tool: Option<SolidId>,
    plane: Option<(Pnt3, Vec3)>,
    rounds: &'static [BooleanOp],
    tol: f64,
    child: Option<BooleanStage>,
    ledger: ChildLedger,
    pieces: Vec<Piece>,
    adjustment: Option<BooleanAdjustment>,
    plan: Plan,
}

impl SheetJob {
    /// 🍃️ Plans the part of the sheet `faces` inside or on `tool` ([`BooleanOp::Intersect`]) or outside it ([`BooleanOp::Cut`]).
    pub fn trim(body: &mut Body, faces: Vec<FaceId>, tool: SolidId, op: BooleanOp, rec: &mut OpRecorder) -> Result<Self, KernelError> {
        require_solid(body, tool)?;
        let rounds: &'static [BooleanOp] = match op {
            BooleanOp::Cut => &[BooleanOp::Cut],
            BooleanOp::Intersect => &[BooleanOp::Intersect],
            BooleanOp::Unite => return Err(BooleanRefusal::SheetOperand.into()),
        };
        Self::new(body, faces, Some(tool), None, rounds, rec)
    }

    /// ✂️ Plans the split of the sheet `faces` by the plane `(origin, normal)`.
    pub fn split(body: &mut Body, faces: Vec<FaceId>, origin: Pnt3, normal: Vec3, rec: &mut OpRecorder) -> Result<Self, KernelError> {
        Self::new(body, faces, None, Some((origin, plane_normal(normal)?)), &[BooleanOp::Intersect, BooleanOp::Cut], rec)
    }

    fn new(body: &mut Body, faces: Vec<FaceId>, tool: Option<SolidId>, plane: Option<(Pnt3, Vec3)>, rounds: &'static [BooleanOp], rec: &mut OpRecorder) -> Result<Self, KernelError> {
        if faces.is_empty() {
            return Err(KernelError::InvalidInput("a sheet needs at least one face / eine Fläche braucht mindestens ein Teilstück".into()));
        }
        let shell = add_shell(body, faces, rec);
        let sheet = add_solid(body, shell, Vec::new(), rec);
        let operands: Vec<SolidId> = std::iter::once(sheet).chain(tool).collect();
        let tol = model_tolerance(body, &operands)?;
        let plan = Plan::new(&[("sheet", rounds.len())]);
        Ok(Self { sheet, tool, plane, rounds, tol, child: None, ledger: ChildLedger::default(), pieces: Vec::new(), adjustment: None, plan })
    }

    /// 🧩️ The result standing for the kept `faces`: nothing, one face or one shell.
    fn piece(body: &mut Body, faces: Vec<FaceId>, rec: &mut OpRecorder) -> Piece {
        match faces[..] {
            [] => Piece::Solids(Vec::new()),
            [face] => Piece::Face(face),
            _ => Piece::Shell(add_shell(body, faces, rec)),
        }
    }
}

impl StagedOperation for SheetJob {
    fn progress(&self) -> StageProgress {
        self.plan.progress()
    }

    fn notices(&self) -> Vec<semio_framework_diagnostic::notice::Notice> {
        self.adjustment.map(BooleanAdjustment::notice).into_iter().collect()
    }

    fn close(&mut self) -> bool {
        !(release_job(&mut self.child) || self.pieces.release())
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        let finished = || KernelError::Operation("sheet job already finished".into());
        let round = *self.rounds.get(self.pieces.len()).ok_or_else(finished)?;
        self.plan.take().ok_or_else(finished)?;
        if self.child.is_none() {
            let tool = match (self.tool, self.plane) {
                (Some(tool), _) => tool,
                (None, Some((origin, normal))) => half_space(body, self.sheet, origin, normal, rec)?,
                (None, None) => return Err(finished()),
            };
            self.tool = Some(tool);
            let stage = BooleanStage::sheet(body, self.sheet, tool, round, self.tol, rec)?;
            self.ledger = ChildLedger::default();
            self.ledger.admit(&mut self.plan, 0, &stage);
            self.child = Some(stage);
        }
        let Some(stage) = self.child.as_mut() else { return Err(finished()) };
        let outcome = stage.advance(body, rec);
        self.ledger.follow(&mut self.plan, 0, stage);
        let faces = match outcome {
            Ok(StageStep::Done(StageOutput::Solid(wrapper))) => body.solid_faces(wrapper),
            Ok(_) => return Ok(StageStep::Working),
            Err(KernelError::Boolean(BooleanError::EmptyResult)) => Vec::new(),
            Err(error) => return Err(error),
        };
        self.child = None;
        if faces.is_empty() {
            self.adjustment = Some(if self.plane.is_some() { BooleanAdjustment::PlaneBesideSolid } else { BooleanAdjustment::SheetTrimmedAway });
        }
        let piece = Self::piece(body, faces, rec);
        self.pieces.push(piece);
        if self.pieces.len() < self.rounds.len() {
            return Ok(StageStep::Working);
        }
        self.plan.settle();
        Ok(StageStep::Done(StageOutput::Pieces(self.pieces.clone())))
    }
}

/// ✂️ Resumable split of a compound: [`SplitJob`] on each member in turn; each side is the compound of the members' parts.
pub struct MemberSplitJob {
    members: Vec<SolidId>,
    origin: Pnt3,
    normal: Vec3,
    tol: f64,
    next: usize,
    child: Option<SplitJob>,
    ledger: ChildLedger,
    sides: [Vec<SolidId>; 2],
    plan: Plan,
}

impl MemberSplitJob {
    /// ✂️ Plans the split of every solid of `members` by the plane `(origin, normal)`.
    pub fn new(body: &Body, members: Vec<SolidId>, origin: Pnt3, normal: Vec3, tol: f64) -> Result<Self, KernelError> {
        require_tol(tol)?;
        for &member in &members {
            require_solid(body, member)?;
        }
        let normal = plane_normal(normal)?;
        let plan = Plan::new(&[("split", members.len())]);
        Ok(Self { members, origin, normal, tol, next: 0, child: None, ledger: ChildLedger::default(), sides: Default::default(), plan })
    }
}

impl StagedOperation for MemberSplitJob {
    fn progress(&self) -> StageProgress {
        self.plan.progress()
    }

    fn notices(&self) -> Vec<semio_framework_diagnostic::notice::Notice> {
        self.sides.iter().any(Vec::is_empty).then(|| BooleanAdjustment::PlaneBesideSolid.notice()).into_iter().collect()
    }

    fn close(&mut self) -> bool {
        !(release_job(&mut self.child) || self.members.release() || self.sides.release())
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        let finished = || KernelError::Operation("split job already finished".into());
        let member = *self.members.get(self.next).ok_or_else(finished)?;
        self.plan.take().ok_or_else(finished)?;
        if self.child.is_none() {
            let child = SplitJob::new(body, member, self.origin, self.normal, self.tol)?;
            self.ledger = ChildLedger::default();
            self.ledger.admit(&mut self.plan, 0, &child);
            self.child = Some(child);
        }
        let Some(child) = self.child.as_mut() else { return Err(finished()) };
        let outcome = child.advance(body, rec)?;
        self.ledger.follow(&mut self.plan, 0, child);
        let StageStep::Done(StageOutput::Sides(sides)) = outcome else { return Ok(StageStep::Working) };
        for (side, solid) in self.sides.iter_mut().zip(sides) {
            side.extend(solid);
        }
        self.child = None;
        self.next += 1;
        if self.next < self.members.len() {
            return Ok(StageStep::Working);
        }
        self.plan.settle();
        Ok(StageStep::Done(StageOutput::Pieces(self.sides.iter().map(|side| Piece::Solids(side.clone())).collect())))
    }
}
