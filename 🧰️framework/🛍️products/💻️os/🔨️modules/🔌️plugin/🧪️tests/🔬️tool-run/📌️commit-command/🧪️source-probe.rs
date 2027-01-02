//! 🪪️ A mounted retained-work probe observes the same original ToolRun across real Source turns.
use super::{TestSnapshot, ToyCommand, ToyRunApp, TOY_COMMIT_TOOL};
use super::super::{TOY_SOURCE_CLOSED, TOY_SOURCE_FIRST, TOY_SOURCE_HOST_TURN, TOY_SOURCE_HOLD, TOY_SOURCE_PROBE, TOY_SOURCE_TURNS};
use semio_framework_job::{OriginalSourceBinding, OriginalSourceTurnIdentity, OriginalTurnFailure, StepContext, receive_original_retained_work};
use semio_framework_tool_run::ToolRunIdentity;
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_plugin_decl_app::tool_contract::ArtifactOwnedToolJobContext;
use semio_plugin_retained_work::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, BoundedArtifactCommandWork};
use std::mem::size_of;

#[derive(Clone, Copy, PartialEq, Eq)]
struct CapturedProof { binding: OriginalSourceBinding, run: ToolRunIdentity, publication: u64, page: usize, first: u8, turn: OriginalSourceTurnIdentity, host_turn: u64 }
pub(super) struct ToySourceProbe { inner: BoundedArtifactCommandWork<ToyRunApp>, enabled: bool, proof: Option<CapturedProof> }
impl ToySourceProbe {
 pub fn new(inner: BoundedArtifactCommandWork<ToyRunApp>) -> Self { Self { inner, enabled: TOY_SOURCE_PROBE.get(), proof: None } }
}
impl ArtifactCommandWork<ToyRunApp> for ToySourceProbe {
 fn tool_id(&self) -> &'static str { TOY_COMMIT_TOOL }
 fn reports_progress(&self) -> bool { false }
 fn extent(&self, command: &ToyCommand, snapshot: &TestSnapshot, interaction: &protocol::InteractionState, context: Option<&ArtifactOwnedToolJobContext<ToyRunApp>>) -> Option<usize> { self.inner.extent(command, snapshot, interaction, context) }
 fn work_demands(&self, input: &ArtifactCommandInputs<'_, ToyRunApp>, maximum: usize) -> Result<RetirementDemand, ValueError> {
  if !self.enabled { return self.inner.work_demands(input, maximum); }
  Ok(RetirementDemand { copy_bytes: size_of::<Option<CapturedProof>>(), depth: 1, ..Default::default() })
 }
 fn step(&mut self, input: &ArtifactCommandInputs<'_, ToyRunApp>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<ToyRunApp>, OriginalTurnFailure> {
  if !self.enabled { return self.inner.step(input, cx); }
  let context = input.context.ok_or_else(|| ValueError::invariant("toy proof has no captured context"))?;
  let view = context.original_tool_run().ok_or_else(|| ValueError::invariant("toy proof has no captured parent"))?;
  let payload = view.payload.ok_or_else(|| ValueError::invariant("toy proof has no captured payload"))?;
  if !payload.complete() || payload.source_identity() != view.identity { return Err(ValueError::invariant("toy proof source identity changed").into()); }
  let binding = OriginalSourceBinding::borrow(cx);
  if self.proof.is_some_and(|proof| !proof.binding.matches(cx) || proof.binding != binding) { return Err(ValueError::invariant("toy proof source binding changed").into()); }
  let page_work = payload.page_lookup_work_demand(0)?;
  let work = page_work.checked_add(2).ok_or_else(|| ValueError::invariant("toy proof work overflow"))?;
  let demand = RetirementDemand { copy_bytes: size_of::<Option<CapturedProof>>(), depth: 1, ..Default::default() };
  let grant = cx.retained_grant();
  if cx.should_yield() || cx.fuel_remaining() < work || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return Ok(ArtifactCommandWorkStep::Pending { stage: "toy-source-budget", preview: &[] }); }
  let Some((result, spent)) = cx.with_original_source_effect(grant, |_, effect| {
   if effect.remaining_work_units()? < work || !effect.funds(demand, work)? { return Ok(None); }
   let turn = effect.work_source_turn().ok_or_else(|| ValueError::invariant("toy proof lacks original Source turn"))?;
   if !effect.performed(work)? { return Err(ValueError::invariant("toy proof exceeded original work")); }
   let (page, _) = payload.borrow_page(0, page_work)?.ok_or_else(|| ValueError::invariant("toy captured page is unavailable"))?;
   let first = *page.first().ok_or_else(|| ValueError::invariant("toy captured page is empty"))?;
   let next = CapturedProof { binding, run: view.identity, publication: payload.publication(), page: page.as_ptr() as usize, first, turn, host_turn: TOY_SOURCE_HOST_TURN.get() };
   if let Some(previous) = self.proof {
    if previous.binding != next.binding || previous.run != next.run || previous.publication != next.publication || previous.page != next.page || previous.first != next.first || previous.turn.issuer() != next.turn.issuer() { return Err(ValueError::invariant("toy captured parent or Source epoch changed")); }
   }
   if self.proof.is_none_or(|previous| previous.host_turn != next.host_turn) {
    self.proof = Some(next); TOY_SOURCE_FIRST.set(first); TOY_SOURCE_TURNS.set(TOY_SOURCE_TURNS.get().saturating_add(1));
    Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
   } else { Ok(Some(RetainedCloneProgress::default())) }
  })? else { return Ok(ArtifactCommandWorkStep::Pending { stage: "toy-source-effect", preview: &[] }); };
  let Some(progress) = result? else { return Ok(ArtifactCommandWorkStep::Pending { stage: "toy-source-effect-budget", preview: &[] }); };
  receive_original_retained_work(cx, RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(progress)), work: spent })?;
  if TOY_SOURCE_TURNS.get() < 2 || TOY_SOURCE_HOLD.get() { return Ok(ArtifactCommandWorkStep::Progress { stage: "toy-source-proof", preview: &[] }); }
  self.inner.step(input, cx)
 }
 fn begin_close(&mut self) { if self.enabled { TOY_SOURCE_CLOSED.set(true); } self.inner.begin_close(); }
 fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }
}
