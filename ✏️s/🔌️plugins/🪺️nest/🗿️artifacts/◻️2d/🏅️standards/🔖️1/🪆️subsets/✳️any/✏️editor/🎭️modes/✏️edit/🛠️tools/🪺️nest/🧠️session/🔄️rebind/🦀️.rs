//! 🔄️ Prepares a replacement sheet model while the active solver still owns its layout.

use super::{conversion, same_problem, Arc, Nest2dSnapshot, PlanarNester, ProblemMapping, ProblemMappingPreparation};
use semio_s_plugin_nest_engine::planar::{
    NestRefusal, PlanarNesterPreparationWorldRetirement, PlanarNesterWorldRetirement, PlanarPlacement, PlanarReplacementPreparation, PlanarReplacementReplay, PlanarReplacementRetirement,
    PlanarReplacementWorldPreparation, PlanarReplacementWorldRetirement,
    PlanarWorldPreparedReplacement, SolverModelRetirementStatus,
};

enum Stage {
    Map(ProblemMappingPreparation),
    Convert(conversion::ProblemPreparation<Arc<Nest2dSnapshot>>, ProblemMapping),
    Compile(PlanarReplacementPreparation),
    BuildWorld(PlanarReplacementWorldPreparation),
    Ready(Result<PlanarWorldPreparedReplacement, NestRefusal>),
}

pub(super) enum RebindStep {
    Pending(RetainedRebind),
    Finished { result: Result<PlanarWorldPreparedReplacement, NestRefusal>, units: u64 },
}

pub(super) struct RetainedRebind {
    pub(super) target: Arc<Nest2dSnapshot>,
    pub(super) units: u64,
    stage: Stage,
}

impl RetainedRebind {
    pub(super) fn new(target: Arc<Nest2dSnapshot>) -> Self {
        Self { stage: Stage::Map(ProblemMappingPreparation::default()), target, units: 0 }
    }

    pub(super) fn matches(&self, target: &Arc<Nest2dSnapshot>) -> bool {
        Arc::ptr_eq(&self.target, target) || same_problem(&self.target, target)
    }

    pub(super) fn advance(mut self, previous: &Nest2dSnapshot, nester: &PlanarNester, should_yield: &mut dyn FnMut() -> bool) -> RebindStep {
        let mut checkpoint = || {
            self.units += 1;
            should_yield()
        };
        self.stage = match self.stage {
            Stage::Map(mut cursor) => match cursor.advance(previous, &self.target, &mut checkpoint) {
                Some(mapping) => Stage::Convert(conversion::ProblemPreparation::new(Arc::clone(&self.target)), mapping),
                None => Stage::Map(cursor),
            },
            Stage::Convert(mut cursor, mapping) => match cursor.advance_until(&mut checkpoint) {
                Some(problem) => match nester.prepare_replacement(problem, mapping) {
                    Ok(cursor) => Stage::Compile(cursor),
                    Err(refusal) => Stage::Ready(Err(refusal)),
                },
                None => Stage::Convert(cursor, mapping),
            },
            Stage::Compile(mut cursor) => match cursor.advance(&mut checkpoint) {
                Ok(Some(replacement)) => Stage::BuildWorld(replacement.prepare_world()),
                Ok(None) => Stage::Compile(cursor),
                Err(refusal) => Stage::Ready(Err(refusal)),
            },
            Stage::BuildWorld(mut cursor) => loop {
                let (spent, prepared) = cursor.advance(1);
                let yielded = spent != 0 && checkpoint();
                if let Some(prepared) = prepared { break Stage::Ready(Ok(prepared)); }
                if yielded || spent == 0 { break Stage::BuildWorld(cursor); }
            },
            Stage::Ready(result) => return RebindStep::Finished { result, units: self.units },
        };
        RebindStep::Pending(self)
    }
}

enum Retiring {
    Map(ProblemMappingPreparation),
    Initial(PlanarNesterPreparationWorldRetirement<std::vec::IntoIter<PlanarPlacement>>),
    Convert(conversion::ProblemPreparationRetirement<Arc<Nest2dSnapshot>>),
    Compile(PlanarReplacementRetirement),
    World(PlanarReplacementWorldRetirement),
    Solver(PlanarNesterWorldRetirement),
}

pub(super) struct RetiringRebind {
    _target: Arc<Nest2dSnapshot>,
    pub(super) units: u64,
    stage: Retiring,
}

impl RetainedRebind {
    pub(super) fn retire(self) -> Option<RetiringRebind> {
        let stage = match self.stage {
            Stage::Map(cursor) => Retiring::Map(cursor),
            Stage::Convert(cursor, _) => Retiring::Convert(cursor.into_retirement()),
            Stage::Compile(cursor) => Retiring::Compile(cursor.into_retirement()),
            Stage::BuildWorld(cursor) => Retiring::World(cursor.into_retirement()),
            Stage::Ready(Ok(prepared)) => Retiring::World(prepared.into_retirement()),
            Stage::Ready(Err(_)) => return None,
        };
        Some(RetiringRebind { _target: self.target, units: 0, stage })
    }
}

pub(super) struct RetainedReplay {
    pub(super) target: Arc<Nest2dSnapshot>,
    pub(super) units: u64,
    pub(super) ready: bool,
    pub(super) cursor: PlanarReplacementReplay,
}

impl RetainedReplay {
    pub(super) fn matches(&self, target: &Arc<Nest2dSnapshot>) -> bool {
        Arc::ptr_eq(&self.target, target) || same_problem(&self.target, target)
    }

    pub(super) fn advance(&mut self, should_yield: &mut dyn FnMut() -> bool) {
        while !self.ready {
            let (spent, done) = self.cursor.advance(1);
            self.units += spent as u64;
            self.ready = done;
            if spent == 0 || should_yield() { break; }
        }
    }
}

fn after_world(
    state: (usize, bool),
    advance_model: impl FnOnce() -> (usize, SolverModelRetirementStatus),
) -> (usize, bool) {
    match state {
        (0, true) => {
            let (spent, status) = advance_model();
            (spent, matches!(status, SolverModelRetirementStatus::Absent | SolverModelRetirementStatus::Shared | SolverModelRetirementStatus::Complete))
        }
        (spent, _) => (spent, false),
    }
}

impl RetiringRebind {
    pub(super) fn initial(target: Arc<Nest2dSnapshot>, preparation: PlanarNesterPreparationWorldRetirement<std::vec::IntoIter<PlanarPlacement>>) -> Self {
        Self { _target: target, units: 0, stage: Retiring::Initial(preparation) }
    }

    pub(super) fn prepared(target: Arc<Nest2dSnapshot>, prepared: PlanarWorldPreparedReplacement) -> Self {
        Self { _target: target, units: 0, stage: Retiring::World(prepared.into_retirement()) }
    }

    pub(super) fn solver(target: Arc<Nest2dSnapshot>, world: PlanarNesterWorldRetirement) -> Self {
        Self { _target: target, units: 0, stage: Retiring::Solver(world) }
    }

    pub(super) fn advance(&mut self, should_yield: &mut dyn FnMut() -> bool) -> bool {
        loop {
            let (spent, done) = match &mut self.stage {
                Retiring::Initial(cursor) => {
                    let (spent, done) = cursor.advance_partial_model(1);
                    if spent > 0 || !done { (spent, false) } else { after_world(cursor.advance(1), || cursor.advance_solver_model(1)) }
                }
                Retiring::Map(cursor) => if cursor.retire_one() { (1, false) } else { (0, true) },
                Retiring::Convert(cursor) => cursor.advance(1),
                Retiring::Compile(cursor) => cursor.advance(1),
                Retiring::World(cursor) => after_world(cursor.advance(1), || cursor.advance_model(1)),
                Retiring::Solver(cursor) => after_world(cursor.advance(1), || cursor.advance_model(1)),
            };
            self.units += spent as u64;
            let yielded = spent != 0 && should_yield();
            if done || yielded || spent == 0 { return done; }
        }
    }
}
