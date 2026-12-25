//! ♻️ Rewrites a Puzzle 2D document with Trinity port graph rules and admits the result as typed Puzzle 2D mutations.

#![allow(clippy::result_large_err)]

#[path = "⚠️refusal/🦀️.rs"]
mod refusal;
#[path = "🕸️projection/🦀️.rs"]
mod projection;
#[path = "🌱️creation/🦀️.rs"]
mod creation;
#[path = "🛠️admission/🦀️.rs"]
mod admission;

pub use admission::{Puzzle2dAdmission, prepare_puzzle2d_effects};
pub use projection::{Puzzle2dProjection, project_puzzle2d};
pub use refusal::{Puzzle2dElement, Puzzle2dRefusal};
pub use semio_s_artifact_puzzle_2d_mutations::Puzzle2dSnapshot;
pub use semio_s_artifact_puzzle_2d_mutations::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation;
pub use semio_s_trinity_port_graph_rewriting as engine;

use engine::{Outcome, Progress, Properties, Rewrite, Rule};

/// 🧮️ Largest number of typed mutations one rewrite publishes as a single undoable group.
pub const PUZZLE2D_REWRITE_MAXIMUM_CHANGES: usize = 4_096;

/// 📦️ Largest number of nodes, handles and edges a document may hold to be rewritten.
pub const PUZZLE2D_REWRITE_MAXIMUM_ITEMS: usize = 16_384;

/// ⏳️ State of a rewrite after one bounded turn.
#[derive(Debug, PartialEq)]
pub enum Puzzle2dTurn {
    Running { steps: usize, changes: usize },
    Done(Vec<Puzzle2dMutation>),
}

/// 🔄️ A resumable rewrite of one Puzzle 2D document. Nothing leaves it before the run converged and every effect was admitted.
pub struct Puzzle2dRewrite {
    rewrite: Rewrite,
    admission: Puzzle2dAdmission,
    step: usize,
    effect: usize,
}

impl Puzzle2dRewrite {
    /// 🆕️ Projects the document and prepares the run.
    ///
    /// # Errors
    /// Refuses documents without an unambiguous port graph and rules the engine rejects.
    pub fn new(snapshot: &Puzzle2dSnapshot, rule: Rule, bindings: Properties) -> Result<Self, Puzzle2dRefusal> {
        let projection = project_puzzle2d(snapshot)?;
        let rule = creation::complete_rule(rule, snapshot);
        let admission = Puzzle2dAdmission::new(snapshot, &rule, projection.handles);
        let rewrite = Rewrite::new(projection.graph, rule, bindings, None).map_err(Puzzle2dRefusal::rule)?;
        Ok(Self { rewrite, admission, step: 0, effect: 0 })
    }

    /// ⏩️ Either admits one pending effect or lets the engine work for about `budget` units.
    ///
    /// # Errors
    /// Refuses the whole run by name; the document was never touched.
    pub fn advance(&mut self, budget: u32) -> Result<Puzzle2dTurn, Puzzle2dRefusal> {
        let done = match self.rewrite.advance(0) {
            Progress::Running { .. } => None,
            Progress::Done(outcome) => Some(outcome),
        };
        if let Some(outcome) = done.as_ref() {
            refuse_outcome(outcome)?;
        }
        if let Some(step) = self.rewrite.steps().get(self.step) {
            match step.effects.get(self.effect) {
                Some(effect) => {
                    self.effect += 1 + usize::from(self.admission.admit(effect, step.effects.get(self.effect + 1))?);
                    if self.admission.changes() > PUZZLE2D_REWRITE_MAXIMUM_CHANGES {
                        return Err(Puzzle2dRefusal::ChangeLimit);
                    }
                }
                None => (self.step, self.effect) = (self.step + 1, 0),
            }
        } else if done.is_some() {
            return Ok(Puzzle2dTurn::Done(self.admission.take()));
        } else if let Progress::Done(outcome) = self.rewrite.advance(budget) {
            refuse_outcome(&outcome)?;
        }
        Ok(Puzzle2dTurn::Running { steps: self.rewrite.steps().len(), changes: self.admission.changes() })
    }

    /// 🛑️ Ends the run; the next turn refuses it as cancelled.
    pub fn cancel(&mut self) {
        self.rewrite.cancel();
    }
}

fn refuse_outcome(outcome: &Outcome) -> Result<(), Puzzle2dRefusal> {
    Err(match outcome {
        Outcome::Converged | Outcome::Completed => return Ok(()),
        Outcome::StepLimit => Puzzle2dRefusal::StepLimit,
        Outcome::SizeLimit => Puzzle2dRefusal::SizeLimit,
        Outcome::MatchLimit => Puzzle2dRefusal::MatchLimit,
        Outcome::Cycle { start, period } => Puzzle2dRefusal::Cycle { start: *start, period: *period },
        Outcome::Cancelled => Puzzle2dRefusal::Cancelled,
        Outcome::Refused(diagnostic) => Puzzle2dRefusal::Rule(diagnostic.clone()),
    })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
