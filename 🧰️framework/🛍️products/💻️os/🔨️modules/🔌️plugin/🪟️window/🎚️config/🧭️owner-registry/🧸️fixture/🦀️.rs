//! 🧸️ Fixture lifetime of the window config owner registry: real declared fixture partitions opened and closed through original turns. See [`super`].

use super::*;

/// 🧪️ The original caller and decoder that birthed the fixture partitions: the partitions hold work on this decoder until the owner closes.
pub struct FixtureLifetime {
    caller: semio_framework_job::OriginalJobFixtureCaller,
    decoder: semio_framework_job::OriginalJobDecodeOwner,
}

const FIXTURE_BANK: semio_framework_job::RetainedCloneGrant = semio_framework_job::RetainedCloneGrant { maximum_items: 1 << 30, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 28, maximum_release_bytes: 1 << 28, maximum_depth: 4096 };

const FIXTURE_TURN: semio_framework_job::RetainedCloneGrant = semio_framework_job::RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 16 * 1024 * 1024, maximum_release_bytes: 16 * 1024 * 1024, maximum_depth: 4096 };

impl FixtureLifetime {
    /// 🧪️ Admits the original fixture caller and its empty decoder.
    pub fn new() -> Self {
        let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(23), semio_framework_job::Generation(1), FIXTURE_BANK, semio_framework_job::default_now_us, u64::MAX, 1 << 28);
        caller.admit_return_table();
        Self { caller, decoder: semio_framework_job::OriginalJobDecodeOwner::empty() }
    }

    /// 🧪️ Opens a real declared fixture partition of `owner` through original turns and returns its captured original header authority.
    pub async fn open_partition(&mut self, owner: &mut dyn ErasedWindowConfigStoreOwner, id: &str) -> Result<WindowConfigAuthority, Fault> {
        let fixture_fault = |error: semio_framework_job::OriginalTurnFailure| Fault::new(FaultOrigin::Framework, FaultCode::new("window-config.fixture-turn"), format!("{error:?}"));
        let mut ready = false;
        for _ in 0..262144 { if self.caller.turn_with_decoder(FIXTURE_TURN, &mut self.decoder, |cx| { let ready = owner.ensure_partition(id, cx)?; cx.settle_receiving_scope().map_err(semio_framework_job::OriginalTurnFailure::from)?; Ok(ready) }).map_err(fixture_fault)? { ready = true; break; } }
        if !ready { return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("window-config.fixture-turn"), "fixture partition did not open within its bounded turns")); }
        let mut authority = None;
        self.caller.turn_with_decoder(FIXTURE_TURN, &mut self.decoder, |cx| { let captured = owner.capture_original_header(id, cx, &mut authority)?; cx.settle_receiving_scope().map_err(semio_framework_job::OriginalTurnFailure::from)?; Ok(captured) }).map_err(fixture_fault)?;
        authority.ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("window-config.fixture-turn"), "fixture capture produced no authority"))
    }

    /// 🧪️ Runs one original turn of the birthing caller and decoder and settles its native receiving scope.
    pub fn turn<R>(&mut self, run: impl FnOnce(&mut semio_framework_job::StepContext<'_>) -> Result<R, semio_framework_job::OriginalTurnFailure>) -> Result<R, semio_framework_job::OriginalTurnFailure> {
        self.caller.turn_with_decoder(FIXTURE_TURN, &mut self.decoder, |cx| { let output = run(cx)?; cx.settle_receiving_scope().map_err(semio_framework_job::OriginalTurnFailure::from)?; Ok(output) })
    }

    /// 🧪️ Runs `step` in original turns until it reports terminal emptiness, then closes the birthing decoder and caller.
    pub fn close(mut self, mut step: impl FnMut(semio_framework_job::RetainedCloneGrant, &mut semio_framework_job::StepContext<'_>) -> Result<bool, String>) {
        let mut done = false;
        for _ in 0..65536 {
            let mut failure = None;
            self.caller.turn_with_decoder(FIXTURE_TURN, &mut self.decoder, |cx| { match step(FIXTURE_TURN, cx) { Ok(terminal) => done = terminal, Err(error) => failure = Some(error) } cx.settle_receiving_scope().map_err(semio_framework_job::OriginalTurnFailure::from)?; Ok(()) }).expect("fixture owner close turn");
            assert!(failure.is_none(), "fixture owner close failed: {failure:?}");
            if done { break; }
        }
        assert!(done, "fixture owner did not close within its bounded turns");
        for _ in 0..65536 { if self.decoder.terminal_is_empty() { break; } self.caller.turn(FIXTURE_TURN, |cx| cx.with_original_retirement(|cx| { self.decoder.close_on_source(cx)?; Ok(()) })).expect("fixture decoder close turn"); }
        assert!(self.decoder.terminal_is_empty(), "fixture decoder did not close within its bounded turns");
        self.caller.retire(FIXTURE_BANK);
    }
}

impl WindowConfigOwnerRegistry {
    /// 🧪️ Opens a real declared fixture partition and returns its original issued authority; the birthing caller and decoder stay with the registry until [`Self::fixture_close`].
    pub async fn fixture_partition_authority(&mut self, kind: &str, id: &str) -> Result<WindowConfigAuthorityIdentity, Fault> {
        let owner = self.owners.get_mut(kind).ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("window-config.fixture-owner"), "fixture partition requires its declared original owner"))?;
        let fixture = self.fixture.get_or_insert_with(FixtureLifetime::new);
        Ok(fixture.open_partition(&mut **owner, id).await?.snapshot.authority)
    }

    /// 🧪️ Runs one original turn of the registry's birthing fixture caller with the registry itself, so every operation shares the caller that opened its partitions.
    pub fn fixture_run<R>(&mut self, run: impl FnOnce(&mut Self, &mut semio_framework_job::StepContext<'_>) -> Result<R, semio_framework_job::OriginalTurnFailure>) -> Result<R, Fault> {
        let mut fixture = self.fixture.take().unwrap_or_else(FixtureLifetime::new);
        let result = fixture.turn(|cx| run(self, cx));
        self.fixture = Some(fixture);
        result.map_err(|error| Fault::new(FaultOrigin::Framework, FaultCode::new("window-config.fixture-turn"), format!("{error:?}")))
    }

    /// 🧪️ Closes every fixture partition, then the birthing decoder and caller, through real original turns.
    pub fn fixture_close(&mut self) {
        let Some(fixture) = self.fixture.take() else { return };
        fixture.close(|grant, cx| { if self.terminal_is_empty() { return Ok(true); } self.close_step_context(grant, cx).map_err(|error| format!("{error:?}"))?; Ok(self.terminal_is_empty()) });
    }
}
