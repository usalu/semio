//! 🧷 Supplies the exact worksheet read and Store authority for the shared revision session.
use super::*;

#[derive(Clone, Copy)]
pub struct SessionIssuer<'a> {
    pub(super) read: Option<WorksheetReadView<'a>>,
    pub(super) owner: Option<(u64, [u8; 32], &'a Arc<XlsxSnapshot>)>,
}

impl<'a> SessionIssuer<'a> {
    pub(super) fn authority(self) -> Result<(u64, [u8; 32], &'a Arc<XlsxSnapshot>), ValueError> {
        self.owner.ok_or_else(invalid_source)
    }

    pub(super) fn reserved(self) -> Result<WorksheetReadView<'a>, ValueError> {
        self.read.ok_or_else(invalid_source)
    }
}

fn invalid_source() -> ValueError { ValueError::invariant("worksheet revision session source changed") }

/// 🛡 Restricts the shared session to the two sealed worksheet revision source types.
#[doc(hidden)]
pub trait SessionSource: WorksheetRevisionSource {
    fn view<'a>(&'a self, issuer: SessionIssuer<'a>, cx: &StepContext<'_>) -> Result<WorksheetReadView<'a>, ValueError>;
    fn receive_authority(&self, issuer: SessionIssuer<'_>, output: &mut Option<WorksheetRevisionAuthority>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure>;
    fn future_birth(
        birth: &mut WorksheetFutureBirth<Self>, publish: bool, cursor: &mut Cursor, source: &mut Source<Self>,
        control: &mut Option<Control>, issuer: SessionIssuer<'_>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> where Self: Sized;
    fn poll(
        driver: &mut WorksheetRevisionDriver<Self>, issuer: SessionIssuer<'_>, output: &mut Option<WorksheetRevisionOutput<Self>>,
        cx: &mut StepContext<'_>,
    ) -> Result<WorksheetRevisionStep, OriginalTurnFailure> where Self: Sized;
    fn begin_close(driver: &mut WorksheetRevisionDriver<Self>, issuer: SessionIssuer<'_>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> where Self: Sized;
}

impl SessionSource for OriginalWorksheetRead {
    fn view<'a>(&'a self, _: SessionIssuer<'a>, cx: &StepContext<'_>) -> Result<WorksheetReadView<'a>, ValueError> {
        let read = self.view();
        if !read.matches_turn(cx) { return Err(invalid_source()); }
        read.retained_scratch_read()?;
        Ok(read)
    }

    fn receive_authority(&self, issuer: SessionIssuer<'_>, output: &mut Option<WorksheetRevisionAuthority>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let (generation, revision, owner) = issuer.authority()?;
        WorksheetRevisionAuthority::receive(self, generation, revision, owner, output, cx)
    }

    fn future_birth(
        birth: &mut WorksheetFutureBirth<Self>, publish: bool, cursor: &mut Cursor, source: &mut Source<Self>,
        control: &mut Option<Control>, issuer: SessionIssuer<'_>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        let (generation, revision, owner) = issuer.authority()?;
        if publish { birth.publish(cursor, source, control, generation, revision, owner, cx) }
        else { birth.allocate(cursor, source, control, generation, revision, owner, cx) }
    }

    fn poll(
        driver: &mut WorksheetRevisionDriver<Self>, issuer: SessionIssuer<'_>, output: &mut Option<WorksheetRevisionOutput<Self>>,
        cx: &mut StepContext<'_>,
    ) -> Result<WorksheetRevisionStep, OriginalTurnFailure> {
        if cx.original_retirement_active() { return driver.close_step(output, cx); }
        let (generation, revision, owner) = issuer.authority()?;
        driver.step(generation, revision, owner, output, cx)
    }

    fn begin_close(driver: &mut WorksheetRevisionDriver<Self>, _: SessionIssuer<'_>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        driver.begin_close(cx)
    }
}

impl SessionSource for ReservedWorksheetRevisionSource {
    fn view<'a>(&'a self, issuer: SessionIssuer<'a>, cx: &StepContext<'_>) -> Result<WorksheetReadView<'a>, ValueError> {
        let read = issuer.reserved()?;
        if self.matches(read, cx) { Ok(read) } else { Err(invalid_source()) }
    }

    fn receive_authority(&self, issuer: SessionIssuer<'_>, output: &mut Option<WorksheetRevisionAuthority>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let (_, _, owner) = issuer.authority()?;
        WorksheetRevisionAuthority::receive_borrowed(issuer.reserved()?, self, owner, output, cx)
    }

    fn future_birth(
        birth: &mut WorksheetFutureBirth<Self>, publish: bool, cursor: &mut Cursor, source: &mut Source<Self>,
        control: &mut Option<Control>, issuer: SessionIssuer<'_>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if publish { birth.publish_borrowed(cursor, source, control, issuer.reserved()?, issuer.authority()?, cx) }
        else { birth.allocate_borrowed(cursor, source, control, issuer.reserved()?, issuer.authority()?, cx) }
    }

    fn poll(
        driver: &mut WorksheetRevisionDriver<Self>, issuer: SessionIssuer<'_>, output: &mut Option<WorksheetRevisionOutput<Self>>,
        cx: &mut StepContext<'_>,
    ) -> Result<WorksheetRevisionStep, OriginalTurnFailure> {
        let read = issuer.reserved()?;
        if cx.original_retirement_active() { driver.close_step_borrowed(read, output, cx) }
        else { driver.step_borrowed(read, output, cx) }
    }

    fn begin_close(driver: &mut WorksheetRevisionDriver<Self>, issuer: SessionIssuer<'_>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        driver.begin_close_borrowed(issuer.reserved()?, cx)
    }
}
