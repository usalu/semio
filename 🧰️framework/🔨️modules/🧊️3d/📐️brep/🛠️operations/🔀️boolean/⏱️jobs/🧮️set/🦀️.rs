//! 🧮️ What a set operation answers: one solid, a group of its disconnected lumps, or nothing with a notice.

use super::*;
use semio_framework_3d_brep_construction::staged::Piece;

/// 🔂️ What still has to run before the result can be read.
enum Source {
    Stage(Box<dyn StagedOperation>),
    Solid(SolidId),
    Nothing,
    Finished,
}

/// 🧮️ Wraps a fuse, cut, intersect or compound cut: an empty result is an empty group, a disconnected one a group of its lumps.
pub struct SetJob {
    source: Source,
    tol: f64,
    empty: bool,
    last: StageProgress,
}

impl SetJob {
    /// 🔀️ Wraps an admitted boolean; admission proving the result empty is a result.
    pub fn new<S: StagedOperation + 'static>(stage: Result<S, KernelError>, tol: f64) -> Result<Self, KernelError> {
        let source = match stage {
            Ok(stage) => Source::Stage(Box::new(stage)),
            Err(KernelError::Boolean(BooleanError::EmptyResult)) => Source::Nothing,
            Err(error) => return Err(error),
        };
        Ok(Self::over(source, tol))
    }

    /// 🪞️ The answer when one operand is empty: the other operand's `solid`, or nothing.
    pub fn answered(solid: Option<SolidId>, tol: f64) -> Self {
        Self::over(solid.map_or(Source::Nothing, Source::Solid), tol)
    }

    fn over(source: Source, tol: f64) -> Self {
        Self { source, tol, empty: false, last: StageProgress { done: 0, total: 1, phase: "boolean", detail: None } }
    }

    /// 🧩️ The solid itself when it is connected, else one solid per lump, each void inside the lump holding it.
    fn lumps(&self, body: &mut Body, solid: SolidId, rec: &mut OpRecorder) -> Result<StageOutput, KernelError> {
        let Some(record) = body.solids.get(solid) else { return Err(KernelError::Operation("boolean result is missing".into())) };
        let (outer, voids, label) = (record.outer, record.inners.clone(), record.label);
        let groups = group_shells(body, &body.shell_faces(outer));
        if groups.len() < 2 {
            return Ok(StageOutput::Solid(solid));
        }
        rec.record_deleted(label);
        body.solids.remove(solid);
        if let Some(label) = body.shells.get(outer).map(|shell| shell.label) {
            rec.record_deleted(label);
        }
        body.shells.remove(outer);
        let shells: Vec<_> = groups.into_iter().map(|group| add_shell(body, group, rec)).collect();
        let probes: Vec<SolidId> = shells.iter().map(|&shell| add_solid(body, shell, Vec::new(), rec)).collect();
        let mut held = vec![Vec::new(); shells.len()];
        for void in voids {
            let inner = add_solid(body, void, Vec::new(), rec);
            let mut home = 0;
            for (index, &lump) in probes.iter().enumerate() {
                if solid_wholly_inside(body, inner, lump, self.tol)? {
                    home = index;
                    break;
                }
            }
            held[home].push(void);
            body.solids.remove(inner);
        }
        for &probe in &probes {
            body.solids.remove(probe);
        }
        let lumps = shells.into_iter().zip(held).map(|(shell, voids)| add_solid(body, shell, voids, rec)).collect();
        Ok(StageOutput::Pieces(vec![Piece::Solids(lumps)]))
    }
}

impl StagedOperation for SetJob {
    fn progress(&self) -> StageProgress {
        match &self.source {
            Source::Stage(stage) => stage.progress(),
            _ => self.last.clone(),
        }
    }

    fn close(&mut self) -> bool {
        match &mut self.source {
            Source::Stage(stage) => {
                if stage.close() {
                    self.source = Source::Finished;
                }
                false
            }
            _ => true,
        }
    }

    fn notices(&self) -> Vec<semio_framework_diagnostic::notice::Notice> {
        self.empty.then(|| BooleanAdjustment::EmptyResult.notice()).into_iter().collect()
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        let solid = match &mut self.source {
            Source::Stage(stage) => match stage.advance(body, rec) {
                Ok(StageStep::Done(StageOutput::Solid(solid))) => Some(solid),
                Err(KernelError::Boolean(BooleanError::EmptyResult)) => None,
                other => return other,
            },
            Source::Solid(solid) => Some(*solid),
            Source::Nothing => None,
            Source::Finished => return Err(KernelError::Operation("set job already finished".into())),
        };
        let done = self.progress().done + 1;
        self.last = StageProgress { done, total: done, phase: "boolean", detail: None };
        self.source = Source::Finished;
        self.empty = solid.is_none();
        Ok(StageStep::Done(match solid {
            Some(solid) => self.lumps(body, solid, rec)?,
            None => StageOutput::Pieces(vec![Piece::Solids(Vec::new())]),
        }))
    }
}
