// DRAFT, never compiled. New file ✏️editor/📥️import-session/🏃️run-job. Same outbox and close ladder as the revalidate
// job (`Outbox`, `borrow_remodel_outcome`, `close_outbox_turn` become `pub(crate)`).

/// 🪙️ Bytes one step cuts into chunks.
const IMPORT_STEP_BYTES: usize = 1 << 20;

/// 🏃️ The import run: offered files in, provisional mutations out.
pub struct ImportRunJob {
    identity: ToolRunIdentity,
    scene: Option<Arc<RemodelingSnapshot>>,
    session: Option<ImportSession>,
    port: ToolRunJobPort,
    blobs: BlobMailbox,
    provisional: u32,
    minted: u32,
    done: bool,
    outbox: Outbox,
    closing: bool,
}

impl ImportRunJob {
    pub fn new(identity: ToolRunIdentity, scene: Arc<RemodelingSnapshot>, port: ToolRunJobPort, blobs: BlobMailbox, provisional: u32) -> Self {
        Self { identity, scene: Some(scene), session: Some(ImportSession::default()), port, blobs, provisional, minted: 0, done: false, outbox: Outbox::default(), closing: false }
    }

    fn step_value<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() {
            return JobOutcomeBorrow::admit_cancelled(cx).map_err(OriginalTurnFailure::from);
        }
        match self.outbox.phase(cx)? {
            OutboxPhase::Building => return self.outbox.advance(cx),
            OutboxPhase::Delivered | OutboxPhase::Retiring => {
                self.outbox.retire_step(cx)?;
                return Ok(None);
            }
            OutboxPhase::Idle => {}
        }
        if self.done {
            return JobOutcomeBorrow::admit_complete(cx, None, None).map_err(OriginalTurnFailure::from);
        }
        let (Some(scene), Some(session)) = (self.scene.as_ref(), self.session.as_mut()) else { return Ok(None) };
        let waiter = BlobWaiter::Task(self.port.request_waker());
        let (identity, minted) = (self.identity, &mut self.minted);
        let mut mint = |kind: &str| {
            *minted += 1;
            format!("{kind}-{}-{}-{minted}", identity.run.run, identity.generation)
        };
        let (mutations, state) = session.step(scene, &self.blobs, Some(&waiter), IMPORT_STEP_BYTES, &mut mint);
        cx.consume_fuel(1);
        if let BlobImportState::Failed(_) = state {
            self.outbox.begin(JobPublicationKind::Fault, Vec::new());
            return Ok(None);
        }
        self.done = session.is_done(state);
        if mutations.is_empty() {
            if !self.done {
                match self.port.take_input_or_wait() {
                    Some(input) => session.take(input, scene, None).into_iter().for_each(|effect| self.port.dispatch(effect)),
                    None if session.can_cut() => self.port.wake(),
                    None => {}
                }
            }
            return Ok(None);
        }
        let mut writer = ToolRunTickWriter::with_provisional_base(self.identity, self.provisional);
        for mutation in &mutations {
            let bytes = protocol::OpBinary::encode_op(mutation).map_err(|_| OriginalTurnFailure::from(ValueError::literal(ValueRefusalKind::InvalidValue, "remodeling.import.op-encode")))?;
            writer.append_op(bytes).map_err(|_| OriginalTurnFailure::from(ValueError::literal(ValueRefusalKind::WorkLimit, "remodeling.import.provisional-cap")))?;
        }
        self.provisional = writer.provisional_len();
        match writer.finish().and_then(|tick| tick.encode().ok()) {
            Some(bytes) => self.outbox.begin(JobPublicationKind::Preview, bytes),
            None => self.outbox.begin(JobPublicationKind::Fault, Vec::new()),
        }
        Ok(None)
    }
}

// `impl InteractiveJob for ImportRunJob`: copy the revalidate job's impl; `close_step` drops `scene` and `session`
// (replacing `head` and `owed`), `terminal_is_empty` is `closing && scene.is_none() && session.is_none() && outbox empty`.

// In `build_tool_run_job` of 🎛️artifact-editor:
//   "import" + Run        => ImportRunJob::new(request.identity, request.snapshot, request.port, request.blobs, provisional)
//   "import" + Revalidate => a job that keeps every provisional op and completes (stored blobs do not depend on the head);
//                            it retracts all when the target stream was deleted meanwhile.
// Tool definition: id "import", mutating, rebase Revalidate, unit ("photos", "Fotos"), stage ("Importing photos",
// "Fotos werden importiert"), name ("Import photos", "Fotos importieren").
