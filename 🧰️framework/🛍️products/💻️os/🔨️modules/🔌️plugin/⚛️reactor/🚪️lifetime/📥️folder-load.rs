//! 🎟 Keeps one native folder reopen on the exact live instance until transfer or paid close.
use semio_framework::kernel::ActorInstanceLifetime;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedWorkPoll, ValueError, retirement::controlled::ControlledRetirement};
use semio_os_kernel::channel::archive_ingress::{
    DocumentArchiveIngressLimits, DocumentArchiveIngressSeal, DocumentArchiveParentPages, FolderDocumentIdentity,
    PagedDocumentArchiveIngress, VerifiedDocumentArchiveParent,
};
use semio_os_kernel::channel::archive_ingress::folder_archive_load::{
    FolderArchiveLoadAction as Action, FolderArchiveLoadKey, FolderArchiveLoadReply as Reply, FolderArchiveLoadRequest,
};

/// 📐️ A folder reopens every archive a document is saved with, so its history may be as long as the archive.
const ARCHIVE_BYTES: usize = semio_os_kernel::channel::DOCUMENT_ARCHIVE_MAXIMUM_BYTES;

const LIMITS: DocumentArchiveIngressLimits = DocumentArchiveIngressLimits {
    archive_bytes: ARCHIVE_BYTES,
    pack_bytes: ARCHIVE_BYTES,
    spr_bytes: ARCHIVE_BYTES,
};

struct Intake {
    key: FolderArchiveLoadKey,
    seal: DocumentArchiveIngressSeal,
    document: FolderDocumentIdentity,
    source: PagedDocumentArchiveIngress,
    verified: Option<VerifiedDocumentArchiveParent>,
    retirement: Option<ControlledRetirement<DocumentArchiveParentPages>>,
    submitted: bool,
}

#[derive(Default)]
pub struct MountedFolderArchiveLoad {
    intake: Option<Box<Intake>>,
}

impl MountedFolderArchiveLoad {
    pub fn turn(
        &mut self,
        live: ActorInstanceLifetime,
        request: FolderArchiveLoadRequest<'_>,
        admitted_target: bool,
        witness: Option<(u64, u64)>,
        submit: impl FnOnce(u64, &mut Option<VerifiedDocumentArchiveParent>, &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure>,
        cx: &mut StepContext<'_>,
    ) -> Result<Reply, OriginalTurnFailure> {
        if request.key.instance != live.instance_id || matches!(request.action, Action::BeginCopy { .. }) { return Ok(Reply::Refused); }
        let scoped = FolderArchiveLoadKey {
            activation: live.activation_generation,
            lifetime: live.guest_lifetime,
            ..request.key
        };
        if let Action::Begin { seal, document, .. } = request.action {
            if !admitted_target || witness.is_none() { return Ok(Reply::Refused); }
            if let Some(intake) = self.intake.as_ref() {
                if intake.key != scoped || intake.seal != seal || !intake.document.matches(document) || !intake.document.matches_witness(witness) { return Ok(Reply::Refused); }
            } else {
                let copy = size_of::<Intake>() + size_of::<Option<Box<Intake>>>();
                let bytes = size_of::<Intake>();
                let charge = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: bytes, ..Default::default() };
                if cx.should_yield() || cx.fuel_remaining() == 0 || !funded(cx, charge) { return Ok(Reply::Pending); }
                let source = PagedDocumentArchiveIngress::new(seal, LIMITS)?;
                let document = FolderDocumentIdentity::from_label(document, witness.expect("checked document witness")).ok_or_else(|| ValueError::invariant("folder document identity is outside its bounded grammar"))?;
                self.intake = Some(Box::new(Intake { key: scoped, seal, document, source, verified: None, retirement: None, submitted: false }));
                cx.consume_retained(charge)?;
                cx.consume_fuel(1);
            }
            return Ok(Reply::Admitted { activation: scoped.activation, lifetime: scoped.lifetime });
        }
        if request.key != scoped { return Ok(Reply::Refused); }
        let Some(intake) = self.intake.as_mut() else {
            return Ok(if matches!(request.action, Action::Cancel) { Reply::Closed } else { Reply::Refused });
        };
        if intake.key != request.key { return Ok(Reply::Refused); }
        if !intake.submitted && !matches!(request.action, Action::Cancel) && !intake.document.matches_witness(witness) { return Ok(Reply::Refused); }

        match request.action {
            Action::Page { offset, bytes } => {
                let Some((turn, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| intake.source.step(offset as usize, bytes, effect))? else {
                    return Ok(Reply::Pending);
                };
                cx.consume_work(work);
                match turn.result {
                    Ok(progress) => cx.consume_retained(progress)?,
                    Err(error) => { cx.consume_retained(error.retained_progress())?; return Ok(Reply::Refused); }
                }
                Ok(if intake.source.accepted() > offset as usize {
                    Reply::Received { through: intake.source.accepted() as u32 }
                } else { Reply::Pending })
            }
            Action::Finish => {
                if let Some(verified) = intake.verified.as_mut() {
                    if verified.folder_identity_bound() { return Ok(Reply::Verified); }
                    let Some((bound, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| verified.bind_folder_identity(&intake.document, effect))? else { return Ok(Reply::Pending) };
                    cx.consume_work(work);
                    if let Some(progress) = bound? { cx.consume_retained(progress)?; return Ok(Reply::Verified); }
                    return Ok(Reply::Pending);
                }
                if !intake.source.ready() {
                    let Some((turn, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| intake.source.finish(effect))? else {
                        return Ok(Reply::Pending);
                    };
                    cx.consume_work(work);
                    match turn.result {
                        Ok(progress) => cx.consume_retained(progress)?,
                        Err(error) => { cx.consume_retained(error.retained_progress())?; return Ok(Reply::Refused); }
                    }
                    return Ok(Reply::Pending);
                }
                let Some((transfer, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| intake.source.take_verified(effect))? else {
                    return Ok(Reply::Pending);
                };
                cx.consume_work(work);
                if let Some((verified, progress)) = transfer? {
                    intake.verified = Some(verified);
                    cx.consume_retained(progress)?;
                    return Ok(Reply::Pending);
                }
                Ok(Reply::Pending)
            }
            Action::Publish => {
                let operation = intake.key.operation().ok_or_else(|| ValueError::invariant("folder archive lost its admitted operation"))?;
                if !intake.submitted {
                    if intake.verified.as_ref().is_none_or(|verified| !verified.folder_identity_bound()) { return Ok(Reply::Refused); }
                    if !submit(operation, &mut intake.verified, cx)? { return Ok(Reply::Pending); }
                    if intake.verified.is_some() {
                        return Err(ValueError::invariant("folder archive recipient did not accept its original pages").into());
                    }
                    intake.submitted = true;
                }
                if self.release(cx)? { Ok(Reply::Submitted) } else { Ok(Reply::Pending) }
            }
            Action::Cancel => if self.cancel(cx)? { Ok(Reply::Closed) } else { Ok(Reply::Pending) },
            Action::Begin { .. } | Action::BeginCopy { .. } => unreachable!("begin is dispatched before the live exchange"),
        }
    }

    pub fn cancel(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Some(intake) = self.intake.as_mut() else { return Ok(true); };
        if let Some(owner) = intake.retirement.as_mut() {
            if owner.terminal_is_empty() { return self.release(cx); }
            let Some((poll, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| owner.step(effect.grant().maximum_copy_bytes, effect))? else {
                return Ok(false);
            };
            cx.consume_work(work);
            if let RetainedWorkPoll::Complete(turn) = poll {
                match turn.result {
                    Ok(step) => cx.consume_retained(step.progress())?,
                    Err(error) => return Err(error.into()),
                }
            }
            return Ok(false);
        }
        if intake.verified.is_some() {
            let charge = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Intake>(), ..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !funded(cx, charge) { return Ok(false); }
            intake.retirement = intake.verified.take().map(|owner| ControlledRetirement::retain(owner.into_pages()));
            cx.consume_retained(charge)?;
            cx.consume_fuel(1);
            return Ok(false);
        }
        if intake.submitted { return self.release(cx); }
        intake.source.cancel();
        let Some((transfer, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| intake.source.take_unverified(effect))? else {
            return Ok(false);
        };
        cx.consume_work(work);
        if let Some((pages, progress)) = transfer? {
            intake.retirement = Some(ControlledRetirement::retain(pages));
            cx.consume_retained(progress)?;
        }
        Ok(false)
    }

    fn release(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let charge = RetainedCloneProgress {
            copied_items: 1, copied_bytes: size_of::<Option<Box<Intake>>>(), released_bytes: size_of::<Intake>(), ..Default::default()
        };
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !funded(cx, charge) { return Ok(false); }
        cx.consume_retained(charge)?;
        cx.consume_fuel(1);
        self.intake.take();
        Ok(true)
    }
}

fn funded(cx: &StepContext<'_>, charge: RetainedCloneProgress) -> bool {
    let grant = cx.retained_grant();
    grant.maximum_depth != 0 && charge.fits(grant)
}
