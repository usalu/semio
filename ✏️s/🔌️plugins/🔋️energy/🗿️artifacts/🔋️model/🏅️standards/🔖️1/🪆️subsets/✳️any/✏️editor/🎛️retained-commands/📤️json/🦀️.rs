//! 📤️ The Energy JSON download streams the original snapshot through the shared canonical writer.
use super::*;
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_pack_json::{ArtifactCanonicalJsonTree, ArtifactCanonicalJsonTreeCursor, retained_alias, retained_alias_demand};
use semio_framework_value::{ErasedSnapshotRetirement, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{RetainedCloneSource, RetainedOwnedProjection}, retirement::controlled::ControlledRetirement};
use semio_plugin::app::{ArtifactDownloadOutput, ArtifactOutputChunks};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWorkStep};
use store::os_store::snapshot_read::{SnapshotRead, SnapshotReadSourceStaging};
use std::mem::size_of;

type App = EditorApp<EnergyModelEditor>;
type Source = RetainedCloneSource<EnergyModelSnapshot, SnapshotRead<EnergyModelSnapshot>>;
const LIMIT: usize = super::ENERGY_MODEL_OUTPUT_BYTES;
const PAGE: usize = ArtifactOutputChunks::CHUNK_BYTES;
const COPY: usize = 2048;

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }
fn demand(copy_bytes: usize, capacity_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, capacity_bytes, depth: 1, ..Default::default() } }

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct Owners {
    read: Option<SnapshotRead<EnergyModelSnapshot>>,
    staging: SnapshotReadSourceStaging<EnergyModelSnapshot>,
    source: Option<Source>,
    chunks: Option<ArtifactOutputChunks>,
    page: Option<Vec<u8>>,
    filename: Option<String>,
}

pub(super) struct JsonExport {
    owners: ControlledRetirement<Owners>,
    projection: Option<RetainedOwnedProjection<dyn ArtifactCanonicalJsonTree>>,
    cursor: Option<ArtifactCanonicalJsonTreeCursor>,
    filled: usize,
    complete: bool,
    closing: bool,
    phase: &'static str,
}

impl Default for JsonExport {
    fn default() -> Self {
        Self { owners: ControlledRetirement::retain(Owners { read: None, staging: Default::default(), source: None, chunks: None, page: None, filename: None }), projection: None, cursor: None, filled: 0, complete: false, closing: false, phase: "energy-json-read" }
    }
}

impl JsonExport {
    fn owners(&self) -> Result<&Owners, ValueError> { self.owners.original().ok_or_else(|| invalid("Energy JSON owners are closing")) }
    fn owners_mut(&mut self) -> Result<&mut Owners, ValueError> { self.owners.original_mut().ok_or_else(|| invalid("Energy JSON owners are closing")) }
    fn valid(&self, generation: u64, revision: [u8; 32]) -> bool {
        self.owners().ok().is_some_and(|owners| owners.read.as_ref().is_some_and(|read| read.commit_authority_matches(generation, revision))
            || owners.staging.original_authority().is_some_and(|read| read.commit_authority_matches(generation, revision))
            || owners.source.as_ref().and_then(Source::original_authority).is_some_and(|read| read.commit_authority_matches(generation, revision)))
    }
    fn changed(cx: &mut StepContext<'_>, quote: RetirementDemand) -> Result<(), OriginalTurnFailure> {
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: quote.copy_bytes, retained_capacity_bytes: quote.capacity_bytes, released_bytes: quote.release_bytes })?;
        cx.consume_fuel(1);
        Ok(())
    }
    fn close_quote(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(cursor) = &self.cursor { return cursor.next_demand(); }
        if let Some(projection) = &self.projection { return projection.next_close_demand(body); }
        if !self.owners.terminal_is_empty() { return self.owners.next_demand(body); }
        Ok(Default::default())
    }

    pub(super) fn work_demands(&self) -> Result<RetirementDemand, ValueError> {
        let owners = self.owners()?;
        match self.phase {
            "energy-json-read" => Ok(demand(2 * size_of::<Option<SnapshotRead<EnergyModelSnapshot>>>(), 0)),
            "energy-json-source" if owners.read.is_some() => Ok(demand(2 * size_of::<Option<SnapshotRead<EnergyModelSnapshot>>>() + size_of::<SnapshotReadSourceStaging<EnergyModelSnapshot>>(), 0)),
            "energy-json-source" if owners.source.as_ref().is_some_and(|source| !source.publication_pending()) && owners.staging.terminal_is_empty() => Ok(demand(size_of::<usize>(), 0)),
            "energy-json-source" => owners.staging.next_demand(),
            "energy-json-alias" if self.projection.is_none() => {
                let source = owners.source.as_ref().ok_or_else(|| invalid("Energy JSON source is absent"))?;
                retained_alias_demand(source.try_borrow()?.project(0, |snapshot| snapshot as &dyn ArtifactCanonicalJsonTree))
            }
            "energy-json-alias" => Ok(ArtifactCanonicalJsonTreeCursor::constructor_demand()),
            "energy-json-pages" => ArtifactOutputChunks::original_birth_demands(LIMIT),
            "energy-json-write" if self.filled != 0 && owners.page.as_ref().is_some_and(|page| page.len() != self.filled) && self.cursor.as_ref().is_some_and(ArtifactCanonicalJsonTreeCursor::is_complete) => Ok(demand(size_of::<usize>(), 0)),
            "energy-json-write" if self.filled == PAGE || (self.filled != 0 && self.cursor.as_ref().is_some_and(ArtifactCanonicalJsonTreeCursor::is_complete)) =>
                Ok(owners.chunks.as_ref().and_then(ArtifactOutputChunks::next_original_push_demands).unwrap_or_default()),
            "energy-json-write" if self.cursor.as_ref().is_some_and(ArtifactCanonicalJsonTreeCursor::is_complete) => Ok(demand(size_of::<Option<ArtifactCanonicalJsonTreeCursor>>() + size_of::<usize>(), 0)),
            "energy-json-write" if owners.page.is_none() => Ok(demand(size_of::<Vec<u8>>() + PAGE, PAGE)),
            "energy-json-write" => self.cursor.as_ref().ok_or_else(|| invalid("Energy JSON writer is absent"))?.next_demand(),
            "energy-json-seal" => Ok(ArtifactOutputChunks::original_seal_demands()),
            "energy-json-publish" => Ok(demand(size_of::<ArtifactDownloadOutput>() + 64, 64)),
            _ => Err(invalid("Energy JSON export phase is invalid")),
        }
    }

    pub(super) fn step(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
        if self.complete || self.closing || cx.is_cancelled() { return Err(invalid("Energy JSON export is closed").into()); }
        let generation = input.operation.generation;
        let revision = input.operation.canonical_base_revision;
        let before = cx.retained_progress();
        if self.phase == "energy-json-read" {
            let read = input.snapshot_read.take_current(generation, revision, cx)?;
            if let Some(read) = read { self.owners_mut()?.read = Some(read); self.phase = "energy-json-source"; }
        } else {
            if !self.valid(generation, revision) { return Err(invalid("Energy JSON export snapshot authority changed").into()); }
            if !cx.should_yield() {
                match self.phase {
                    "energy-json-source" => self.seal_source(cx)?,
                    "energy-json-alias" => self.alias(cx)?,
                    "energy-json-pages" => {
                        if ArtifactOutputChunks::original_birth_admit(LIMIT, &mut self.owners_mut()?.chunks, cx)? { self.phase = "energy-json-write"; }
                    }
                    "energy-json-write" => self.write(cx)?,
                    "energy-json-seal" => {
                        if self.owners()?.chunks.as_ref().ok_or_else(|| invalid("Energy JSON pages are absent"))?.seal_original(cx)? { self.phase = "energy-json-publish"; }
                    }
                    "energy-json-publish" => {
                        let quote = demand(size_of::<ArtifactDownloadOutput>() + 64, 64);
                        if cx.retained_work_can_enter(quote) {
                            let owners = self.owners_mut()?;
                            let name = owners.filename.take().ok_or_else(|| invalid("Energy JSON filename is absent"))?;
                            let chunks = owners.chunks.take().ok_or_else(|| invalid("Energy JSON pages are absent"))?;
                            let mime = "application/json".to_owned();
                            let encoding = "identity".to_owned();
                            let capacity = mime.capacity() + encoding.capacity();
                            let download = ArtifactDownloadOutput::new(name, mime, Some(encoding), chunks)?;
                            self.complete = true;
                            Self::changed(cx, RetirementDemand { capacity_bytes: capacity, ..quote })?;
                            return Ok(ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() });
                        }
                    }
                    _ => return Err(invalid("Energy JSON export phase is invalid").into()),
                }
            }
        }
        Ok(if before == cx.retained_progress() { ArtifactCommandWorkStep::Pending { stage: self.phase, preview: b"" } } else { ArtifactCommandWorkStep::Progress { stage: self.phase, preview: b"" } })
    }

    fn seal_source(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let owners = self.owners_mut()?;
        if owners.read.is_some() {
            let quote = demand(2 * size_of::<Option<SnapshotRead<EnergyModelSnapshot>>>() + size_of::<SnapshotReadSourceStaging<EnergyModelSnapshot>>(), 0);
            if cx.retained_work_can_enter(quote) {
                let read = owners.read.take().unwrap();
                if let Err((error, read)) = owners.staging.begin(read) { owners.read = Some(read); return Err(error.into()); }
                Self::changed(cx, quote)?;
            }
        } else if owners.source.as_ref().is_some_and(|source| !source.publication_pending()) && owners.staging.terminal_is_empty() {
            let quote = demand(size_of::<usize>(), 0);
            if cx.retained_work_can_enter(quote) { self.phase = "energy-json-alias"; Self::changed(cx, quote)?; }
        } else {
            let quote = owners.staging.next_demand()?;
            if cx.retained_work_can_enter(quote) {
                let grant = cx.retained_grant();
                if let Some((turn, work)) = cx.with_original_source_effect(grant, |_, effect| owners.staging.step(&mut owners.source, effect))? {
                    cx.consume_work(work);
                    let progress = turn.result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?.progress();
                    cx.consume_retained(progress)?;
                }
            }
        }
        Ok(())
    }

    fn alias(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if self.projection.is_none() {
            let source = self.owners()?.source.as_ref().ok_or_else(|| invalid("Energy JSON source is absent"))?;
            let root = source.try_borrow()?.project(0, |snapshot| snapshot as &dyn ArtifactCanonicalJsonTree);
            let quote = retained_alias_demand(root)?;
            if !cx.retained_work_can_enter(quote) { return Ok(()); }
            let grant = cx.retained_grant();
            let mut projected = None;
            if let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| { projected = retained_alias(root, effect)?; Ok::<_, ValueError>(()) })? {
                cx.consume_work(work);
                result?;
                if let Some((projection, receipt)) = projected { self.projection = Some(projection); cx.consume_retained(receipt)?; }
            }
        } else {
            let quote = ArtifactCanonicalJsonTreeCursor::constructor_demand();
            if !cx.retained_work_can_enter(quote) { return Ok(()); }
            let projection = self.projection.take().unwrap();
            match ArtifactCanonicalJsonTreeCursor::admit(projection, cx.retained_grant()) {
                Ok((cursor, receipt)) => { self.cursor = Some(cursor); self.phase = "energy-json-pages"; cx.consume_retained(receipt)?; cx.consume_fuel(1); }
                Err((error, projection)) => { self.projection = Some(projection); return Err(error.into()); }
            }
        }
        Ok(())
    }

    fn write(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if self.cursor.as_ref().is_some_and(ArtifactCanonicalJsonTreeCursor::is_complete) {
            if self.filled != 0 { return self.flush(cx); }
            let quote = demand(size_of::<Option<ArtifactCanonicalJsonTreeCursor>>() + size_of::<usize>(), 0);
            if cx.retained_work_can_enter(quote) {
                self.cursor = None;
                self.phase = "energy-json-seal";
                Self::changed(cx, quote)?;
            }
            return Ok(());
        }
        if self.filled == PAGE { return self.flush(cx); }
        if self.owners()?.page.is_none() {
            let quote = demand(size_of::<Vec<u8>>() + PAGE, PAGE);
            if cx.retained_work_can_enter(quote) {
                let mut page = Vec::new();
                page.try_reserve_exact(PAGE).map_err(|_| invalid("Energy JSON page allocation refused"))?;
                page.resize(PAGE, 0);
                let actual = page.capacity();
                self.owners_mut()?.page = Some(page);
                Self::changed(cx, RetirementDemand { capacity_bytes: actual, ..quote })?;
            }
            return Ok(());
        }
        let quote = self.cursor.as_ref().ok_or_else(|| invalid("Energy JSON writer is absent"))?.next_demand()?;
        if !cx.retained_work_can_enter(quote) { return Ok(()); }
        let grant = cx.retained_grant();
        let cursor = self.cursor.as_mut().unwrap();
        let owners = self.owners.original_mut().ok_or_else(|| invalid("Energy JSON owners are closing"))?;
        let page = owners.page.as_mut().unwrap();
        let end = (self.filled + COPY).min(PAGE);
        if let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| cursor.advance(&mut page[self.filled..end], effect))? {
            cx.consume_work(work);
            let step = result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
            self.filled += step.written_bytes;
            cx.consume_retained(step.ownership.progress())?;
        }
        Ok(())
    }

    fn flush(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let filled = self.filled;
        let owners = self.owners_mut()?;
        let chunks = owners.chunks.as_ref().ok_or_else(|| invalid("Energy JSON pages are absent"))?;
        let page = owners.page.as_mut().ok_or_else(|| invalid("Energy JSON page is absent"))?;
        if page.len() != filled {
            let quote = demand(size_of::<usize>(), 0);
            if cx.retained_work_can_enter(quote) { page.truncate(filled); Self::changed(cx, quote)?; }
            return Ok(());
        }
        if chunks.push_original(&mut owners.page, None, cx)? { self.filled = 0; }
        Ok(())
    }

    pub(super) fn set_filename(&mut self, name: String) { self.owners.original_mut().expect("new Energy JSON owner").filename = Some(name); }
    pub(super) fn begin_close(&mut self) { self.closing = true; if let Some(cursor) = &mut self.cursor { cursor.begin_close(); } }
    pub(super) fn is_empty(&self) -> bool { self.closing && self.cursor.is_none() && self.projection.is_none() && self.owners.terminal_is_empty() }
    pub(super) fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.close_quote(body)
    }
    pub(super) fn close(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.begin_close();
        let grant = cx.retained_grant();
        let body = grant.maximum_copy_bytes;
        let quote = self.close_quote(body)?;
        let birth = self.owners.requires_original_birth();
        if self.cursor.is_none() && self.projection.is_none() && (birth || self.owners.requires_original_control()) {
            if cx.retirement_should_yield() || !cx.retained_work_can_enter(quote) {
                return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() });
            }
            let Some((poll, performed)) = cx.with_original_source_effect(grant, |cx, effect| {
                cx.with_native_retirement(|native| native.with_original_close(|loan| {
                    Ok(if birth { self.owners.close_original_birth_step(loan, grant) }
                        else { self.owners.close_original_step(loan, body, effect) })
                }))
            })? else { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); };
            let turn = match poll {
                Ok(RetainedWorkPoll::Complete(turn)) => turn,
                Ok(RetainedWorkPoll::Pending { work }) => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work },
                Err(error) => { cx.consume_work(performed); return Err(error.into()); }
            };
            let progress = semio_framework_job::receive_original_retained_work(cx, turn)?.progress();
            return Ok(if self.is_empty() { InteractiveJobCloseStep::Complete { progress } } else { InteractiveJobCloseStep::Pending { progress } });
        }
        let step = semio_framework_job::close_original_effect_step(cx, quote, |effect| {
            if let Some(cursor) = &mut self.cursor {
                let result = cursor.close_step(effect).map_err(Into::into);
                return RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() });
            }
            if let Some(projection) = &mut self.projection { return projection.close_step(body, effect); }
            self.owners.step(body, effect)
        })?;
        if self.cursor.as_ref().is_some_and(ArtifactCanonicalJsonTreeCursor::terminal_is_empty) { self.cursor = None; }
        if self.projection.as_ref().is_some_and(|owner| owner.terminal_is_empty()) { self.projection = None; }
        Ok(if self.is_empty() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { InteractiveJobCloseStep::Pending { progress: step.progress() } })
    }
}
