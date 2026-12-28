//! ♻️ Controlled retirement of a completed tessellation owner.

use semio_framework_3d_brep_tessellation::TessellationJob;
use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
use semio_framework_value::retirement::controlled::ControlledRetirement;

pub(super) struct TessellationRetirement {
    owner: Option<ControlledRetirement<TessellationJob>>,
    wallet: AuthoringWallet,
    stalls: u8,
}

impl TessellationRetirement {
    pub(super) fn new(owner: ControlledRetirement<TessellationJob>) -> Self {
        let grant = RetainedCloneGrant { maximum_items: 1 << 30, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 1 << 10 };
        Self { owner: Some(owner), wallet: AuthoringWallet::new(grant, 1_000_000_000_000), stalls: 0 }
    }

    pub(super) fn step(&mut self) -> Result<(bool, bool), ()> {
        let owner = self.owner.as_mut().ok_or(())?;
        if owner.terminal_is_empty() { return Ok((true, true)); }
        let body = owner.next_demand(0).map_err(|_| ())?.copy_bytes;
        let demand = owner.next_demand(body).map_err(|_| ())?;
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        let (turn, _) = self.wallet.run_settled(grant, 1 << 20, |effect| owner.step(body, effect)).map_err(|_| ())?.ok_or(())?;
        let step = turn.result.map_err(|_| ())?;
        let progress = step.progress();
        self.wallet.post(progress).map_err(|_| ())?;
        let progressed = progress != Default::default() || owner.terminal_is_empty();
        if !progressed {
            self.stalls += 1;
            if self.stalls == 64 { return Err(()); }
        } else { self.stalls = 0; }
        Ok((owner.terminal_is_empty(), progressed))
    }
}

impl Drop for TessellationRetirement {
    fn drop(&mut self) {
        if let Some(owner) = self.owner.take() {
            if owner.terminal_is_empty() { drop(owner); } else { owner.abandon(); }
        }
    }
}
