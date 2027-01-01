//! 🧭️ Owns one mounted range from initial membership through second revalidation.

use super::{
    NativeRangeMembershipProgress, ShellNativeRangeAuthorization, ShellNativeRangeRevalidated,
    ShellNativeRangeRevalidation, ShellNativeRangeWorker, ShellNativeRangeWorkerStart,
    ShellNativeRangeWorkerStatus, ShellSyncChannel, ShellSyncOwner,
};
use semio_renderer_wgpu_program_bridge::ProgramBridgeEntry;

enum Phase {
    Authorized(ShellNativeRangeAuthorization),
    Worker(ShellNativeRangeWorker),
}

/// 🧷️ Keeps the mounted lease and worker while the Shell document remains current.
pub struct ShellNativeRangeTransfer {
    owner: ShellSyncOwner,
    phase: Option<Phase>,
    query: Option<ShellNativeRangeRevalidation>,
    revalidated: Option<ShellNativeRangeRevalidated>,
}

impl ShellNativeRangeTransfer {
    /// 📥️ Starts from the first actor-confirmed authorization.
    pub fn new(authorization: ShellNativeRangeAuthorization) -> Self {
        Self {
            owner: authorization.owner().clone(), phase: Some(Phase::Authorized(authorization)),
            query: None, revalidated: None,
        }
    }

    /// 🪪️ Names the mounted application and instance for checkout exclusion and query dispatch.
    pub fn owner(&self) -> &ShellSyncOwner { &self.owner }

    /// 🔒️ Keeps an already submitted second actor query from being overtaken.
    pub fn querying_instance(&self, instance: u32) -> bool {
        self.query.as_ref().is_some_and(|query| query.querying_instance(instance))
    }

    /// ⏭️ Advances one lease, worker or second-query action without waiting on I/O.
    pub fn advance(&mut self, channel: &ShellSyncChannel, checkout_held: bool, program: ProgramBridgeEntry) -> NativeRangeMembershipProgress {
        use NativeRangeMembershipProgress::{Advanced, Discard, Pending, Refused};
        if program.plugin_id != self.owner.plugin_id { return Discard; }
        if matches!(self.phase, Some(Phase::Authorized(_))) {
            let Some(Phase::Authorized(authorization)) = self.phase.take() else { return Discard; };
            return match ShellNativeRangeWorker::launch(authorization, channel) {
                Ok(worker) => { self.phase = Some(Phase::Worker(worker)); Advanced }
                Err((ShellNativeRangeWorkerStart::Full, authorization)) => {
                    self.phase = Some(Phase::Authorized(authorization));
                    Pending
                }
                Err((ShellNativeRangeWorkerStart::Unbound, _)) => Discard,
                Err(_) => Refused("native range worker setup was refused".into()),
            };
        }
        let Some(Phase::Worker(worker)) = self.phase.as_ref() else { return Discard; };
        if !worker.is_current(channel) || worker.deadline_elapsed() == Some(true) { return Discard; }
        if let Some(error) = worker.take_fault() {
            return Refused(format!("Native range worker failed. {error:?}").into());
        }
        match worker.status() {
            Some(ShellNativeRangeWorkerStatus::Binding) => match worker.try_bind(channel) {
                Ok(true) => Advanced,
                Ok(false) => Pending,
                Err(error) => Refused(format!("Native range binding failed. {error:?}").into()),
            },
            Some(ShellNativeRangeWorkerStatus::Ready) => {
                if self.query.is_some() { return Pending; }
                self.query = worker.try_stage_revalidation(channel);
                if self.query.is_some() { Advanced } else { Pending }
            }
            Some(ShellNativeRangeWorkerStatus::Revalidating) => self.advance_query(channel, checkout_held, program),
            Some(ShellNativeRangeWorkerStatus::Closed | ShellNativeRangeWorkerStatus::CleanupBlocked) => Discard,
            _ => Pending,
        }
    }

    fn advance_query(
        &mut self, channel: &ShellSyncChannel, checkout_held: bool, program: ProgramBridgeEntry,
    ) -> NativeRangeMembershipProgress {
        use NativeRangeMembershipProgress::{Advanced, Discard, Pending, Refused};
        if self.revalidated.is_some() { return Pending; }
        let Some(Phase::Worker(worker)) = self.phase.as_ref() else { return Discard; };
        let Some(mut query) = self.query.take() else { return Discard; };
        let progress = query.advance(channel, checkout_held, program);
        match progress {
            Discard | Refused(_) => progress,
            Advanced | Pending => match worker.try_accept_revalidation(query, channel) {
                Ok(revalidated) => { self.revalidated = Some(revalidated); Advanced }
                Err(query) => { self.query = Some(query); progress }
            },
        }
    }
}
