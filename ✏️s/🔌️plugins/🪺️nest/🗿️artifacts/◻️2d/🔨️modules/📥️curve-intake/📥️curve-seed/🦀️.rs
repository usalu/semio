//! 🧮️ Paid parsing and field admission for one immutable Curve payload.
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext, receive_original_retained_work};
use semio_framework_value::{DslValue, NativeDecodeControl, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_plugin::{CapturedJsonSession, CapturedPayloadJsonSource, JsonError, JsonMemberProjection, JsonPaidSessionStep, JsonReadLimits};
use std::mem::size_of;
use semio_framework_tool_run::ToolRunIdentity;

const MEMBERS: [&str; 4] = ["linear", "sourceRevision", "linearProvisional", "phase"];
const VALIDATION_WORK: u64 = 128;
const ORIGINAL_FRONTIERS_PER_TURN: usize = 128;

#[derive(Clone, Copy, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum Phase { Admit, Parse, Receive, Index, Scan, Validate, Ready, Refused, Taken }

#[derive(Clone, Copy, PartialEq, Eq, semio_framework_value::RetireOwned)]
struct CommandSource {
    binding: OriginalSourceBinding,
    identity: usize,
    epoch: Option<u64>,
}

impl CommandSource {
    fn original(cx: &StepContext<'_>) -> Result<Self, ValueError> {
        let parent = cx.original_source_parent()?;
        parent.validate_borrowed_context(cx)?;
        Ok(Self { binding: OriginalSourceBinding::borrow(cx), identity: parent.source_identity()?, epoch: cx.original_source_epoch() })
    }
}

/// 🧳️ Holds all intermediate owners until controlled retirement or one paid result handoff.
#[derive(semio_framework_value::RetireOwned)]
pub struct CurveSeedRead {
    projection: Option<JsonMemberProjection>,
    parsed: Option<DslValue>,
    session: Option<CapturedJsonSession>,
    source: Option<Box<CapturedPayloadJsonSource>>,
    revision: [u8; 32],
    identity: ToolRunIdentity,
    publication: u64,
    frame_verified: bool,
    binding: Option<CommandSource>,
    phase: Phase,
}

/// 📦️ A validated field and the exact immutable frame that supplied it.
#[derive(semio_framework_value::RetireOwned)]
pub struct CurveFrameProjection {
    identity: ToolRunIdentity,
    publication: u64,
    binding: CommandSource,
    receiver: Option<u64>,
    result: Option<semio_s_artifact_nest_2d_run::inferences::linear::Nest2dLinearResult>,
    taken: bool,
    projection: Option<JsonMemberProjection>,
}
impl CurveFrameProjection {
    /// 🪪️ Returns the producing run of the retained projection.
    pub fn identity(&self) -> ToolRunIdentity { self.identity }
    /// 🔢️ Returns the captured payload publication.
    pub fn publication(&self) -> u64 { self.publication }
    /// 👁️ Borrows the validated original field until the receiver takes it.
    pub fn projection(&self) -> Option<&JsonMemberProjection> { self.projection.as_ref() }
    /// 📥️ Transfers only this frame's field to a receiver on its original command.
    pub fn capture_into(&mut self, receiver: &mut semio_s_artifact_nest_2d_run::curve_receiver::CurveLinearReceiver, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.binding != CommandSource::original(cx)? { return Err(ValueError::invariant("Curve frame changed its original command").into()); }
        if self.taken || !receiver.matches_source(cx, self.binding.binding) || self.receiver.is_some_and(|id| id != receiver.identity()) { return Err(ValueError::invariant("Curve frame changed its receiver").into()); }
        if self.receiver.is_none() {
            let bytes = size_of::<Option<u64>>();
            let work = bytes as u64 + 1;
            let admitted = source_turn(cx, (demand(bytes), work), |_, effect| {
                charge(effect, work)?;
                self.receiver = Some(receiver.identity());
                Ok((true, receipt(bytes)))
            })?;
            if admitted.is_none() { return Ok(false); }
        }
        if self.projection.is_none() { return Ok(true); }
        receiver.capture(cx, self.binding.binding, &mut self.projection)
    }
    /// 📥️ Receives the typed result only from the native owner that took this frame.
    pub fn receive_result(&mut self, receiver: &mut semio_s_artifact_nest_2d_run::curve_receiver::CurveLinearReceiver, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.binding != CommandSource::original(cx)? || self.receiver != Some(receiver.identity()) || self.projection.is_some() || self.taken { return Err(ValueError::invariant("Curve result changed its frame or receiver").into()); }
        if self.result.is_some() { return Ok(true); }
        receiver.take(cx, self.binding.binding, &mut self.result)
    }
    /// 🧩️ Binds the exact Store read and moves this frame's typed rows into the warm source.
    /// The caller reserves return of the source and its original seed before this admission.
    pub fn admit_warm_source_original(&mut self, snapshot: &std::sync::Arc<semio_s_artifact_nest_2d_run::schema::snapshot::Nest2dSnapshot>, read: &semio_plugin::retained_command::ArtifactCommandSnapshotRead<'_, semio_s_artifact_nest_2d_run::schema::snapshot::Nest2dSnapshot>, output: &mut Option<semio_s_artifact_nest_2d_run::curve_fill_source::CapturedCurveFillSource>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        use semio_s_artifact_nest_2d_run::{curve_fill_source::CapturedCurveFillSource, nest::CapturedCurveSeed};
        if self.binding != CommandSource::original(cx)? || self.taken || self.result.is_none() || output.is_some() { return Err(ValueError::invariant("Curve warm source handoff is not ready").into()); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        let extra = size_of::<Option<semio_s_artifact_nest_2d_run::inferences::linear::Nest2dLinearResult>>() + size_of::<Option<CapturedCurveSeed>>() + size_of::<Option<CapturedCurveFillSource>>() + size_of::<bool>();
        let base = CapturedCurveFillSource::admission_demand();
        let copy_bytes = base.copy_bytes.checked_add(extra).ok_or_else(|| ValueError::invariant("Curve warm source copy quote overflow"))?;
        let work = CapturedCurveFillSource::admission_work().checked_add(2).ok_or_else(|| ValueError::invariant("Curve warm source work quote overflow"))?;
        let quote = (RetirementDemand { copy_bytes, ..base }, work);
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(cx.retained_grant(), quote.0) {
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(cx.original_source_total_grant(), quote.0) { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "Curve warm source exceeds its original grant").into()); }
            return Ok(false);
        }
        if cx.fuel_remaining() < work.saturating_add(64) { return Ok(false); }
        cx.consume_fuel(64);
        if read.operation.canonical_base_revision != self.identity.base_revision { return Err(ValueError::invariant("Curve warm source changed its document revision").into()); }
        read.validate_current(snapshot.as_ref(), cx)?;
        if snapshot.rules.linear.is_none() { return Err(ValueError::invariant("Curve warm source has no authored plan").into()); }
        source_turn(cx, quote, |_, effect| {
            charge(effect, 1)?;
            let admitted = nested(effect, extra, |effect| {
                let mut seed = Some(CapturedCurveSeed { identity: self.identity, publication: self.publication, result: self.result.take().expect("validated Curve result") });
                let turn = CapturedCurveFillSource::admit(snapshot, self.identity, self.identity.base_revision, &mut seed, effect);
                match turn.result {
                    Ok(Some(value)) => Ok(Some(value)),
                    Ok(None) => { self.result = seed.take().map(|seed| seed.result); Ok(None) }
                    Err(error) => { self.result = seed.take().map(|seed| seed.result); Err(error.with_retained_progress(receipt(extra))) }
                }
            })??;
            let Some((source, progress)) = admitted else { return Ok((false, receipt(extra))); };
            self.taken = true;
            *output = Some(source);
            Ok((true, augmented(progress, extra)?))
        }).map(|result| result.unwrap_or(false))
    }

    /// 🌱️ Transfers the original typed rows and their exact frame identity to warm preparation.
    pub fn take_seed_original(&mut self, output: &mut Option<semio_s_artifact_nest_2d_run::nest::CapturedCurveSeed>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.binding != CommandSource::original(cx)? || self.taken || self.result.is_none() || output.is_some() { return Err(ValueError::invariant("Curve seed handoff is not ready").into()); }
        let bytes = size_of::<Option<semio_s_artifact_nest_2d_run::inferences::linear::Nest2dLinearResult>>() + size_of::<semio_s_artifact_nest_2d_run::nest::CapturedCurveSeed>() + size_of::<bool>();
        let work = bytes as u64 + 1;
        source_turn(cx, (demand(bytes), work), |_, effect| {
            charge(effect, work)?;
            *output = Some(semio_s_artifact_nest_2d_run::nest::CapturedCurveSeed { identity: self.identity, publication: self.publication, result: self.result.take().expect("validated Curve result") });
            self.taken = true;
            Ok((true, receipt(bytes)))
        }).map(|result| result.unwrap_or(false))
    }
}

/// 🛤️ One source turn's result with its actual retained allocation and copy receipt.
pub enum CurveSeedReadStep {
    Progress(RetainedCloneProgress),
    Yielded,
    Ready,
    Refused(RetainedCloneProgress),
}

fn demand(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn funded(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(effect.grant().maximum_items != 0 && effect.remaining_work_units()? >= work && effect.funds(demand, work)?)
}
fn charge(effect: &mut RetainedAllocationEffect<'_>, work: u64) -> Result<(), ValueError> {
    if effect.performed(work)? { Ok(()) } else { Err(ValueError::invariant("Curve seed work exceeded its grant")) }
}
fn receipt(copy_bytes: usize) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() }
}
fn augmented(mut progress: RetainedCloneProgress, extra: usize) -> Result<RetainedCloneProgress, ValueError> {
    progress.copied_items = progress.copied_items.max(1);
    progress.copied_bytes = progress.copied_bytes.checked_add(extra).ok_or_else(|| ValueError::invariant("Curve seed receipt overflow"))?;
    Ok(progress)
}
fn combined(total: RetainedCloneProgress, progress: RetainedCloneProgress) -> Result<RetainedCloneProgress, OriginalTurnFailure> {
    total.checked_add(progress).map_err(|error| {
        let mut failure: OriginalTurnFailure = error.into();
        failure.effects = total.saturating_add(progress);
        failure
    })
}
fn quoted(base: RetirementDemand, work: u64, extra: usize) -> Result<(RetirementDemand, u64), ValueError> {
    let copy_bytes = base.copy_bytes.checked_add(extra).ok_or_else(|| ValueError::invariant("Curve seed quote overflow"))?;
    let work = work.checked_add(1).ok_or_else(|| ValueError::invariant("Curve seed work quote overflow"))?;
    Ok((RetirementDemand { copy_bytes, depth: base.depth.max(1), ..base }, work))
}
fn turn<T, E: From<ValueError>>(effect: &mut RetainedAllocationEffect<'_>, execute: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<T,E>) -> RetainedWorkOutcome<T,E> {
    let boundary = effect.performed_boundary();
    let result = execute(effect);
    match effect.performed_since(boundary) {
        Ok(work) => RetainedWorkOutcome { result, work },
        Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 },
    }
}
fn nested<T>(effect: &mut RetainedAllocationEffect<'_>, extra: usize, execute: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> T) -> Result<T, ValueError> {
    let mut grant = effect.grant();
    grant.maximum_copy_bytes -= extra;
    let work = effect.remaining_work_units()? - 1;
    Ok(execute(&mut effect.nested_within(grant, work)))
}

fn source_turn<T>(cx: &mut StepContext<'_>, quote: (RetirementDemand, u64), operation: impl FnOnce(&mut NativeDecodeControl<'_>, &mut RetainedAllocationEffect<'_>) -> Result<(T, RetainedCloneProgress), ValueError>) -> Result<Option<T>, OriginalTurnFailure> {
    cx.original_source_parent()?.validate_borrowed_context(cx)?;
    if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < quote.1 { return Ok(None); }
    let grant = cx.retained_grant();
    if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, quote.0) {
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(cx.original_source_total_grant(), quote.0) {
            return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "Curve seed frontier exceeds its remaining original grant").into());
        }
        return Ok(None);
    }
    let mut output = None;
    let Some((result, work)) = cx.with_original_source_effect(grant, |cx, effect| {
        let mut checkpoint = |_| !cx.is_cancelled() && !cx.should_yield();
        let mut control = NativeDecodeControl::new_retained(&mut checkpoint);
        operation(&mut control, effect).map(|(value, progress)| {
            output = Some(value);
            RetainedCloneStep::Progress(progress)
        })
    })? else { return Ok(None); };
    receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
    Ok(output)
}

fn paid_json_failure(error: JsonError) -> ValueError {
    match error {
        JsonError::Native(error) => error,
        _ => ValueError::invariant("Curve intake returned a JSON fault outside its retained session"),
    }
}

impl CurveSeedRead {
    /// 📏️ Quotes the inline reader and the work of installing the stable source owner.
    pub fn birth_quote() -> (RetirementDemand, u64) { (demand(size_of::<Self>()), size_of::<Self>() as u64 + 1) }

    /// 🎟️ Moves the already admitted source under its current original effect.
    pub fn admit(source: &mut Option<Box<CapturedPayloadJsonSource>>, revision: [u8; 32], control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(Self, RetainedCloneProgress)>, ValueError> {
        Self::admit_bound(source, revision, None, false, control, effect)
    }

    fn admit_bound(source: &mut Option<Box<CapturedPayloadJsonSource>>, revision: [u8; 32], binding: Option<CommandSource>, frame_verified: bool, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(Self, RetainedCloneProgress)>, ValueError> {
        turn(effect, |effect| {
            let (demand, work) = Self::birth_quote();
            if !funded(effect, demand, work)? { return Ok(None); }
            control.checkpoint()?;
            if !source.as_ref().is_some_and(|source| source.identity().base_revision == revision) {
                return Err(ValueError::invariant("Curve seed source is absent or belongs to a different revision"));
            }
            let identity = source.as_ref().expect("validated source").identity();
            let publication = source.as_ref().expect("validated source").publication();
            charge(effect, work)?;
            Ok(Some((Self { projection: None, parsed: None, session: None, source: source.take(), revision, identity, publication, frame_verified, binding, phase: Phase::Admit }, receipt(demand.copy_bytes))))
        })
    }

    /// 🧷️ Installs the reader in a resident command under its genuine original caller.
    pub fn admit_original(source: &mut Option<Box<CapturedPayloadJsonSource>>, revision: [u8; 32], output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if output.is_some() { return Err(ValueError::invariant("Curve reader output is occupied").into()); }
        let binding = CommandSource::original(cx)?;
        source_turn(cx, Self::birth_quote(), |control, effect| {
            let admitted = Self::admit_bound(source, revision, Some(binding), false, control, effect).result?;
            let Some((reader, progress)) = admitted else { return Ok((false, Default::default())); };
            *output = Some(reader);
            Ok((true, progress))
        }).map(|result| result.unwrap_or(false))
    }

    /// 🪪️ Admits only the exact captured run and publication under the original caller.
    pub(crate) fn admit_frame_original(source: &mut Option<Box<CapturedPayloadJsonSource>>, expected: semio_framework_tool_run::payload_stream::ToolRunPayloadView<'_>, identity: ToolRunIdentity, publication: u64, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if output.is_some() { return Err(ValueError::invariant("Curve reader output is occupied").into()); }
        let binding = CommandSource::original(cx)?;
        let extra = size_of::<ToolRunIdentity>() + size_of::<u64>();
        let mut quote = quoted(Self::birth_quote().0, Self::birth_quote().1, extra)?;
        quote.1 = quote.1.checked_add(extra as u64).ok_or_else(|| ValueError::invariant("Curve frame admission work overflow"))?;
        source_turn(cx, quote, |control, effect| {
            charge(effect, extra as u64)?;
            if !source.as_ref().is_some_and(|source| source.identity() == identity && source.publication() == publication && source.payload().same_source(expected)) {
                return Err(ValueError::invariant("Curve source changed its captured frame"));
            }
            let admitted = nested(effect, extra, |effect| Self::admit_bound(source, identity.base_revision, Some(binding), true, control, effect))?.result?;
            let Some((reader, progress)) = admitted else { return Ok((false, receipt(extra))); };
            *output = Some(reader);
            Ok((true, augmented(progress, extra)?))
        }).map(|result| result.unwrap_or(false))
    }

    /// 📸️ Retains the exact eligible captured payload under this command's original Source.
    /// The caller must reserve the source's full controlled return before admitting it.
    pub fn capture_context_original<A: semio_plugin::app::ArtifactApp>(context: &semio_plugin::app::ArtifactOwnedToolJobContext<A>, revision: [u8; 32], output: &mut Option<Box<CapturedPayloadJsonSource>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if output.is_some() { return Err(ValueError::invariant("Curve capture output is occupied").into()); }
        CommandSource::original(cx)?;
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        let (base, work) = context.original_tool_payload_json_quote()?.ok_or_else(|| ValueError::invariant("Curve command has no captured run"))?;
        let extra = size_of::<Option<Box<CapturedPayloadJsonSource>>>();
        let quote = quoted(base, work, extra)?;
        let grant = cx.retained_grant();
        if grant.maximum_items < 2 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, quote.0) {
            let total = cx.original_source_total_grant();
            if total.maximum_items < 2 || !semio_framework_value::retained_clone::retained_clone_grant_admits(total, quote.0) { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "Curve capture exceeds its original grant").into()); }
            return Ok(false);
        }
        if cx.fuel_remaining() < quote.1.saturating_add(128) { return Ok(false); }
        cx.consume_fuel(128);
        if context.canonical_base_revision != revision { return Err(ValueError::invariant("Curve command context changed its revision").into()); }
        let run = context.original_tool_run().ok_or_else(|| ValueError::invariant("Curve command has no captured run"))?;
        let publication = semio_s_artifact_nest_2d_run::nest::captured_curve_publication(&run, revision).ok_or_else(|| ValueError::invariant("Curve command captured an ineligible frame"))?;
        let identity = run.identity;
        source_turn(cx, quote, |_, effect| {
            let admitted = nested(effect, extra, |effect| context.retain_original_tool_payload_json(identity, publication, effect))?.result?;
            let Some((source, progress)) = admitted else { return Ok((false, Default::default())); };
            charge(effect, 1)?;
            *output = Some(source);
            Ok((true, augmented(progress, extra)?))
        }).map(|result| result.unwrap_or(false))
    }

    /// 🎟️ Binds the parsed frame to the retained command's genuine immutable context.
    pub fn admit_context_original<A: semio_plugin::app::ArtifactApp>(source: &mut Option<Box<CapturedPayloadJsonSource>>, context: &semio_plugin::app::ArtifactOwnedToolJobContext<A>, revision: [u8; 32], output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if output.is_some() { return Err(ValueError::invariant("Curve reader output is occupied").into()); }
        CommandSource::original(cx)?;
        let extra = size_of::<ToolRunIdentity>() + size_of::<u64>();
        let mut quote = quoted(Self::birth_quote().0, Self::birth_quote().1, extra)?;
        quote.1 = quote.1.checked_add(extra as u64).ok_or_else(|| ValueError::invariant("Curve frame admission work overflow"))?;
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < quote.1.saturating_add(128) { return Ok(false); }
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(cx.retained_grant(), quote.0) {
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(cx.original_source_total_grant(), quote.0) { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "Curve frame admission exceeds its original grant").into()); }
            return Ok(false);
        }
        cx.consume_fuel(128);
        if context.canonical_base_revision != revision { return Err(ValueError::invariant("Curve command context changed its revision").into()); }
        let run = context.original_tool_run().ok_or_else(|| ValueError::invariant("Curve command has no captured run"))?;
        let publication = semio_s_artifact_nest_2d_run::nest::captured_curve_publication(&run, revision).ok_or_else(|| ValueError::invariant("Curve command captured an ineligible frame"))?;
        let expected = run.payload.ok_or_else(|| ValueError::invariant("Curve command has no captured payload"))?;
        Self::admit_frame_original(source, expected, run.identity, publication, output, cx)
    }

    fn validate_original(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if self.binding != Some(CommandSource::original(cx)?) {
            return Err(ValueError::invariant("Curve seed read changed its original command"));
        }
        Ok(())
    }

    /// 📖️ Advances bounded quoted frontiers and returns their exact combined receipt.
    pub fn advance_original(&mut self, limits: JsonReadLimits, cx: &mut StepContext<'_>) -> Result<CurveSeedReadStep, OriginalTurnFailure> {
        self.validate_original(cx)?;
        let mut total = RetainedCloneProgress::default();
        let mut advanced = false;
        for _ in 0..ORIGINAL_FRONTIERS_PER_TURN {
            if cx.is_cancelled() || cx.should_yield() { break; }
            let quote = self.next_quote().map_err(|error| {
                let mut failure: OriginalTurnFailure = paid_json_failure(error).into();
                failure.effects = total.saturating_add(failure.effects);
                failure
            })?;
            let Some(quote) = quote else {
                if advanced { return Ok(CurveSeedReadStep::Progress(total)); }
                return Ok(if self.phase == Phase::Ready { CurveSeedReadStep::Ready } else { CurveSeedReadStep::Refused(total) });
            };
            let step = source_turn(cx, quote, |control, effect| {
                let step = self.advance(limits, control, effect).result.map_err(paid_json_failure)?;
                let progress = match &step {
                    CurveSeedReadStep::Progress(progress) | CurveSeedReadStep::Refused(progress) => *progress,
                    _ => Default::default(),
                };
                Ok((step, progress))
            }).map_err(|mut failure| { failure.effects = total.saturating_add(failure.effects); failure })?;
            match step {
                Some(CurveSeedReadStep::Progress(progress)) => {
                    total = combined(total, progress)?;
                    advanced = true;
                }
                Some(CurveSeedReadStep::Refused(progress)) => return Ok(CurveSeedReadStep::Refused(combined(total, progress)?)),
                Some(CurveSeedReadStep::Ready) => return Ok(if advanced { CurveSeedReadStep::Progress(total) } else { CurveSeedReadStep::Ready }),
                Some(CurveSeedReadStep::Yielded) | None => break,
            }
        }
        Ok(if advanced { CurveSeedReadStep::Progress(total) } else { CurveSeedReadStep::Yielded })
    }

    /// 📥️ Moves the checked projection to caller-owned staging on the original command.
    pub fn take_original(&mut self, output: &mut Option<JsonMemberProjection>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate_original(cx)?;
        if output.is_some() { return Err(ValueError::invariant("Curve projection output is occupied").into()); }
        source_turn(cx, Self::output_quote(), |control, effect| {
            let Some((projection, progress)) = self.take(control, effect).result? else { return Ok((false, Default::default())); };
            *output = Some(projection);
            Ok((true, progress))
        }).map(|result| result.unwrap_or(false))
    }

    /// 📤️ Transfers the validated field together with its exact captured frame witness.
    pub fn take_frame_original(&mut self, output: &mut Option<CurveFrameProjection>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate_original(cx)?;
        if !self.frame_verified || output.is_some() { return Err(ValueError::invariant("Curve frame output is unverified or occupied").into()); }
        let extra = size_of::<CurveFrameProjection>();
        let quote = quoted(Self::output_quote().0, Self::output_quote().1, extra)?;
        source_turn(cx, quote, |control, effect| {
            let taken = nested(effect, extra, |effect| self.take(control, effect))?.result?;
            let Some((projection, progress)) = taken else { return Ok((false, Default::default())); };
            charge(effect, 1)?;
            *output = Some(CurveFrameProjection { identity: self.identity, publication: self.publication, binding: self.binding.expect("validated original binding"), receiver: None, result: None, taken: false, projection: Some(projection) });
            Ok((true, augmented(progress, extra)?))
        }).map(|result| result.unwrap_or(false))
    }

    /// 📐️ Quotes only the next frontier without observing or decoding a payload byte.
    pub fn next_quote(&self) -> Result<Option<(RetirementDemand, u64)>, JsonError> {
        let phase = size_of::<Phase>();
        let value = match self.phase {
            Phase::Admit => quoted(CapturedJsonSession::birth_demand(), CapturedJsonSession::birth_work()?, size_of::<Option<CapturedJsonSession>>() + phase)?,
            Phase::Parse => match self.session.as_ref().and_then(|session| session.next_demand().transpose()).transpose()? {
                Some(quote) => quoted(quote.retained, quote.minimum_work, phase)?,
                None => (demand(phase), 1),
            },
            Phase::Receive => {
                let (base, work) = self.session.as_ref().and_then(CapturedJsonSession::handoff_demand).ok_or_else(|| ValueError::invariant("Curve seed output has no handoff"))?;
                quoted(base, work, size_of::<Option<DslValue>>() + phase)?
            }
            Phase::Index => quoted(JsonMemberProjection::birth_demand(), JsonMemberProjection::birth_work(), size_of::<Option<JsonMemberProjection>>() + phase)?,
            Phase::Scan => quoted(JsonMemberProjection::scan_demand(), JsonMemberProjection::scan_work(), phase)?,
            Phase::Validate => (demand(phase), VALIDATION_WORK),
            Phase::Ready | Phase::Refused | Phase::Taken => return Ok(None),
        };
        Ok(Some(value))
    }

    /// ▶️ Advances one admitted parse, projection or validation frontier.
    pub fn advance(&mut self, limits: JsonReadLimits, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<CurveSeedReadStep, JsonError> {
        turn(effect, |effect| self.advance_inner(limits, control, effect))
    }

    fn advance_inner(&mut self, limits: JsonReadLimits, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<CurveSeedReadStep, JsonError> {
        use CurveSeedReadStep as Step;
        let phase_bytes = size_of::<Phase>();
        let Some((demand, work)) = self.next_quote()? else {
            return Ok(if self.phase == Phase::Ready { Step::Ready } else { Step::Refused(Default::default()) });
        };
        if !funded(effect, demand, work)? { return Ok(Step::Yielded); }
        control.checkpoint()?;
        let progress = match self.phase {
            Phase::Admit => {
                let extra = size_of::<Option<CapturedJsonSession>>() + phase_bytes;
                let admitted = nested(effect, extra, |effect| CapturedJsonSession::admit(&mut self.source, limits, control, effect))?.result?;
                let Some((session, progress)) = admitted else { return Ok(Step::Yielded); };
                charge(effect, 1)?;
                self.session = Some(session);
                self.phase = Phase::Parse;
                augmented(progress, extra)?
            }
            Phase::Parse => {
                let session = self.session.as_mut().expect("admitted session");
                if session.next_demand()?.is_none() {
                    let step = session.advance(control, effect).result?;
                    charge(effect, 1)?;
                    match step {
                        JsonPaidSessionStep::Ready => { self.phase = Phase::Receive; receipt(phase_bytes) }
                        JsonPaidSessionStep::Fault(_) => { self.phase = Phase::Refused; return Ok(Step::Refused(receipt(phase_bytes))); }
                        _ => return Err(ValueError::invariant("unquoted Curve parse advanced").into()),
                    }
                } else {
                    let step = nested(effect, phase_bytes, |effect| session.advance(control, effect))?.result?;
                    match step {
                        JsonPaidSessionStep::Progress(progress) => progress,
                        JsonPaidSessionStep::Fault(progress) => {
                            charge(effect, 1)?;
                            self.phase = Phase::Refused;
                            return Ok(Step::Refused(augmented(progress, phase_bytes)?));
                        }
                        JsonPaidSessionStep::Yielded => return Ok(Step::Yielded),
                        JsonPaidSessionStep::Ready => return Err(ValueError::invariant("quoted Curve parse has no frontier").into()),
                    }
                }
            }
            Phase::Receive => {
                let extra = size_of::<Option<DslValue>>() + phase_bytes;
                let session = self.session.as_mut().expect("admitted session");
                let Some((root, progress)) = nested(effect, extra, |effect| session.take_output(control, effect))?.result? else { return Ok(Step::Yielded); };
                charge(effect, 1)?;
                self.parsed = Some(root);
                self.phase = Phase::Index;
                augmented(progress, extra)?
            }
            Phase::Index => {
                let extra = size_of::<Option<JsonMemberProjection>>() + phase_bytes;
                let Some((projection, progress)) = nested(effect, extra, |effect| JsonMemberProjection::admit(&mut self.parsed, &MEMBERS, 0, effect))?.result? else { return Ok(Step::Yielded); };
                charge(effect, 1)?;
                self.projection = Some(projection);
                self.phase = Phase::Scan;
                augmented(progress, extra)?
            }
            Phase::Scan => {
                let projection = self.projection.as_mut().expect("admitted projection");
                let step = nested(effect, phase_bytes, |effect| projection.advance(effect))?.result?;
                if matches!(step, semio_framework_value::RetainedCloneStep::Complete(_)) {
                    charge(effect, 1)?;
                    self.phase = Phase::Validate;
                    augmented(step.progress(), phase_bytes)?
                } else { step.progress() }
            }
            Phase::Validate => {
                let projection = self.projection.as_ref().expect("admitted projection");
                charge(effect, VALIDATION_WORK)?;
                if !semio_s_artifact_nest_2d_run::nest::curve_frame_members_allowed(self.revision, projection.member(1), projection.member(2), projection.member(3), projection.member(0)) {
                    self.phase = Phase::Refused;
                    return Ok(Step::Refused(receipt(phase_bytes)));
                }
                self.phase = Phase::Ready;
                receipt(phase_bytes)
            }
            Phase::Ready | Phase::Refused | Phase::Taken => unreachable!("terminal phases have no normal-work quote"),
        };
        Ok(Step::Progress(progress))
    }

    /// 📦️ Quotes handing the validated field owner to the typed receiver.
    pub fn output_quote() -> (RetirementDemand, u64) { (demand(size_of::<Option<JsonMemberProjection>>() + size_of::<Phase>()), 1) }

    /// 🛬️ Moves the original projected owner exactly once after validation and funding.
    pub fn take(&mut self, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(JsonMemberProjection, RetainedCloneProgress)>, ValueError> {
        turn(effect, |effect| {
            if self.phase != Phase::Ready { return Err(ValueError::invariant("Curve seed projection is not ready")); }
            let (demand, work) = Self::output_quote();
            if !funded(effect, demand, work)? { return Ok(None); }
            control.checkpoint()?;
            charge(effect, work)?;
            let projection = self.projection.take().ok_or_else(|| ValueError::invariant("Curve seed projection is absent"))?;
            self.phase = Phase::Taken;
            Ok(Some((projection, receipt(demand.copy_bytes))))
        })
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
