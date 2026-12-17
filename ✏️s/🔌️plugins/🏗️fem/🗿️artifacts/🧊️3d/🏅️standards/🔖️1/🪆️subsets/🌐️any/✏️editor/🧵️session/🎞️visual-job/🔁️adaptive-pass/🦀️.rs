//! 🔁️ Adaptive passes of the mounted session: the loop between its numerical children. A pass is one numerical child over the meshes the size demands of the passes before produce; when its estimate asks for another pass the child and the solver view retire through their own close ladders, one bounded step per turn, and a fresh pair starts at the first stage. The displayed lease stays until the last pass publishes.

use super::*;
use semio_s_artifact_fem_3d_engine::fem3d_engine::adaptive::{Fem3dAdaptiveStatus, SizePoint, ZzError};

//#region 🔁️AdaptivePasses
/// 🔁️ The adaptive loop of one mounted session between its passes: the status the readout shows (target, every finished pass, why it stopped), the size demands of the next pass (shared by every round of a pass), the estimates and the round of the pass in flight (one round per watched source) and whether the session is retiring a pass or a round.
#[derive(Default)]
pub struct Fem3dAdaptivePasses {
    pub status: Fem3dAdaptiveStatus,
    pending: Vec<SizePoint>,
    errors: Vec<ZzError>,
    round: usize,
    request: Fem3dResultRequest,
    retiring: bool,
    fresh_pass: bool,
}

impl Fem3dAdaptivePasses {
    /// 🎚️ The loop of `doc`: enabled when its mesh settings ask for `adaptive`.
    pub fn new(doc: &Fem3dSnapshot) -> Self {
        Self { status: Fem3dAdaptiveStatus::of(doc), ..Self::default() }
    }

    /// 🧭️ Whether the session is retiring a pass: the numerical child and the solver view close and a new pair starts.
    pub fn retiring(&self) -> bool {
        self.retiring
    }

    /// 📬️ Whether a pass joined the history since the last call: the session asks the host for a refresh then, so the readout shows every pass as it finishes instead of the whole history at the end.
    pub fn take_fresh_pass(&mut self) -> bool {
        std::mem::take(&mut self.fresh_pass)
    }

    /// 🏁️ Takes what a finished child recorded: its pass joins the history; the loop ended (`true`, the child's fields are the result) or another pass is wanted (`false`, the session now retires the child).
    pub fn finish(&mut self, child: &mut Fem3dNumericalChild) -> bool {
        if std::mem::take(&mut child.adaptive_round_done) {
            self.errors = std::mem::take(&mut child.adaptive_errors);
            self.round = child.adaptive_round + 1;
            self.request = child.request;
            self.retiring = true;
            return false;
        }
        let Some(record) = child.adaptive_record.take() else { return true };
        self.status.history.push(record);
        self.fresh_pass = true;
        match child.adaptive_stop.take() {
            Some(stop) => {
                self.status.stop = Some(stop);
                true
            }
            None => {
                self.pending = std::mem::take(&mut child.adaptive_next);
                self.errors = Vec::new();
                self.round = 0;
                self.request = child.request;
                self.status.iteration = child.adaptive_pass + 1;
                self.retiring = true;
                false
            }
        }
    }

    /// 🧹️ One bounded step of the retirement of a pass: the numerical child closes, then the solver view (its backing credit is returned), then the next pass's child and a new solver view of `nodes` fields start. `Ok(true)` once they started.
    pub fn retire(&mut self, numerical: &mut Option<Box<Fem3dNumericalChild>>, solver: &mut Option<Fem3dSolverView>, backing: &mut Fem3dBackingCredit, freshness: Fem3dVisualFreshness, nodes: usize, context: &mut StepContext<'_>) -> Result<bool, Fem3dNumericalFailure> {
        let grant = context.retained_grant();
        context.consume_fuel(1);
        if let Some(child) = numerical.as_mut() {
            if !child.terminal_is_empty() {
                context.with_original_retirement(|context| child.close_step(context, grant))?;
                return Ok(false);
            }
            *numerical = None;
            return Ok(false);
        }
        if let Some(view) = solver.as_mut() {
            let (terminal, items, bytes) = view.close_step(grant.maximum_release_bytes);
            if items != 0 && !backing.release(items, bytes) {
                return Err((b"fem3d.numerical-adaptive-credit".to_vec()).into());
            }
            if terminal {
                *solver = None;
            }
            return Ok(false);
        }
        *numerical = Some(Box::new(Fem3dNumericalChild::new_pass(self.pending.clone(), self.status.iteration, self.round, self.request, std::mem::take(&mut self.errors))));
        *solver = Some(Fem3dSolverView::new(freshness, nodes));
        self.retiring = false;
        Ok(true)
    }
}
//#endregion 🔁️AdaptivePasses
