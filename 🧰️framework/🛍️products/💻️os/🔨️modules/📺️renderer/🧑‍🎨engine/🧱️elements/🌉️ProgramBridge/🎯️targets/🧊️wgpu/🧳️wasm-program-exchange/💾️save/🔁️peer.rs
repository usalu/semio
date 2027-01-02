//! 🌉 Addresses the real bounded native KernelClient and returns one correlated SPR reply.
use super::driver;
use super::super::{KernelClient, wasm_program_exchange::{app_frame_program_fault, exchange, next_seq, read_app_document_identity}};
use protocol::{AppCommand, AppDocumentIdentity, AppFrame};
use semio_renderer_wgpu_contracts::ProgramFault;

pub(super) struct SavePeer<'a> { pub(super) client: &'a KernelClient, pub(super) instance: u32 }

impl driver::NativeMediaPeer for SavePeer<'_> {
    fn next_seq(&mut self) -> u64 { next_seq() }

    async fn request(&mut self, command: AppCommand, sequence: u64) -> Result<AppFrame, driver::NativeMediaRequestFault> {
        let outcome = exchange(self.client, self.instance, vec![command]).await.map_err(driver::NativeMediaRequestFault::Exchange)?;
        driver::one_save_reply(outcome.frames, sequence, app_frame_program_fault)
    }

    async fn current(&mut self, instance: u32) -> Result<AppDocumentIdentity, String> {
        if instance != self.instance { return Err("native Save changed its application instance".into()); }
        read_app_document_identity(self.client, instance).await.map_err(|error| error.to_string())
    }
}

pub async fn save_media(
    client: &KernelClient, owner: &AppDocumentIdentity, declaration: &super::NativeMediaDeclaration,
    selection: Option<&super::super::native_handle_doors::ProgramMediaPlaybackResource>, path: &std::path::Path,
    archive_member: Option<&str>, cancelled: impl Fn() -> bool, progress: impl FnMut(u64),
) -> Result<driver::NativeSaveOutcome, ProgramFault> {
    use driver::NativeMediaPeer;
    let mut peer = SavePeer { client, instance: owner.app_instance_id };
    if cancelled() || peer.current(owner.app_instance_id).await? != *owner || cancelled() {
        return Ok(driver::NativeSaveOutcome::Cancelled);
    }
    let format = driver::NativeMediaFormat { port: &declaration.port, kind: &declaration.format_kind,
        mime: &declaration.mime, media_type: declaration.media_type, reference: declaration.reference, variant: declaration.variant() };
    let duration = std::time::Duration::from_secs(120);
    if archive_member.is_some() && (selection.is_some() || !declaration.reference || declaration.reference_only
        || declaration.port != semio_framework::NATURAL_FILE_PORT_ID) {
        return Err("ZIP Save requires a declared streamed natural file".into());
    }
    if declaration.reference_only {
        if selection.is_some() { return Err("Save selection requires a byte output".into()); }
        let deadline = std::time::Instant::now().checked_add(duration).ok_or("invalid Save duration")?;
        let current = || !cancelled() && std::time::Instant::now() < deadline;
        let mut progress = progress;
        return super::reference::save_reference(&mut peer, owner, &format, path, &current, &mut progress).await;
    }
    if selection.is_some_and(|resource| resource.media_type != declaration.mime) {
        return Err("Save selection does not match the declared media type".into());
    }
    let selection = selection.map(|resource| driver::NativeSaveSelection {
        instance: resource.instance, port: &resource.port, document: &resource.parent_document_id,
        revision: resource.revision, generation: resource.generation, variant: resource.variant,
        window_id: resource.window_id.as_deref(), window_config_generation: resource.window_config_generation,
    });
    let destination = match archive_member {
        Some(member) => driver::SaveDestination::Zip { path, member },
        None => driver::SaveDestination::File(path),
    };
    driver::save(&mut peer, owner, &format, selection.as_ref(), destination, duration, cancelled, progress).await
}

/// 🎧 Captures one selected playback export after its document authority is rechecked.
pub async fn capture_selected_media(
    client: &KernelClient, owner: &AppDocumentIdentity, declaration: &super::NativeMediaDeclaration,
    resource: &super::super::native_handle_doors::ProgramMediaPlaybackResource, maximum: usize,
    cancelled: impl Fn() -> bool, progress: impl FnMut(u64),
) -> Result<Option<Vec<u8>>, ProgramFault> {
    use driver::NativeMediaPeer;
    let mut peer = SavePeer { client, instance: owner.app_instance_id };
    if cancelled() || peer.current(owner.app_instance_id).await? != *owner || cancelled() { return Ok(None); }
    if declaration.reference_only || resource.media_type != declaration.mime {
        return Err("Save selection does not match the declared byte output".into());
    }
    let format = driver::NativeMediaFormat { port: &declaration.port, kind: &declaration.format_kind,
        mime: &declaration.mime, media_type: declaration.media_type, reference: false, variant: declaration.variant() };
    let selection = driver::NativeSaveSelection { instance: resource.instance, port: &resource.port,
        document: &resource.parent_document_id, revision: resource.revision, generation: resource.generation,
        variant: resource.variant, window_id: resource.window_id.as_deref(),
        window_config_generation: resource.window_config_generation };
    let mut output = None;
    let result = driver::save(&mut peer, owner, &format, Some(&selection),
        driver::SaveDestination::Memory { maximum: maximum.min(driver::MAX_TOTAL), output: &mut output },
        std::time::Duration::from_secs(120), cancelled, progress).await?;
    match result {
        driver::NativeSaveOutcome::Delivered => output.ok_or_else(|| "Save did not capture bytes".into()).map(Some),
        driver::NativeSaveOutcome::Cancelled => Ok(None),
        driver::NativeSaveOutcome::ReferenceRequired => Err("Save requires a byte output".into()),
    }
}

/// 📦 Collects a bounded snapshot Pack while fencing the source's live revision.
pub async fn read_snapshot_pack(
    client: &KernelClient, instance: u32, document: &str, revision: u64, checkpoint: Option<&str>,
    cancelled: impl Fn() -> bool, mut progress: impl FnMut(u64, u64),
) -> Result<Vec<u8>, String> {
    let owner = AppDocumentIdentity { app_instance_id: instance, parent_document_id: Some(document.into()), base_revision: revision };
    let mut peer = SavePeer { client, instance };
    super::snapshot::collect(&mut peer, &owner, checkpoint, &cancelled, &mut progress).await
}
