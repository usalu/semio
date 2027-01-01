//! 🔗️ Pages a canonical stored byte file through the native World asset response.
use super::*;
use replication::{byte_link, byte_links, parse_byte_file_url, ByteTreeKind};
use semio_framework_blob_folder::{guest_read_bounded, BlobError};

struct NativeWorldBlobScope {
    binding: semio_framework_blob_folder::NativeBlobBinding,
    witness: program_bridge::NativeWindowWitness,
    sources: semio_framework_blob_folder::NativeBlobReadScope,
    durable: std::sync::Arc<[semio_framework_blob_folder::BlobFolder]>,
}

enum ScopeCapture { Busy, Unscoped, Gone, Scoped(NativeWorldBlobScope) }

fn capture_scope<R: MailboxRuntime>(mailbox: &RuntimeMailbox<R>, fetch: &RendererAssetFetchOwner) -> ScopeCapture {
    let RendererAssetFetchOwner::World { surface_token, .. } = fetch else { return ScopeCapture::Unscoped };
    let Ok(runtime) = mailbox.0.try_lock() else { return ScopeCapture::Busy };
    let Some(interaction) = runtime.interaction() else { return ScopeCapture::Busy };
    let Some(world) = interaction.shell.surfaces.world3d_states.get_token(*surface_token) else { return ScopeCapture::Gone };
    let Some(window) = world.session.window_instance_id.as_deref() else { return ScopeCapture::Unscoped };
    let Some(session) = interaction.shell.docs.window_document_session(window, &interaction.shell.plugins) else { return ScopeCapture::Unscoped };
    let Some(owner) = interaction.shell.sync.active_sync_owner() else { return ScopeCapture::Unscoped };
    if owner.plugin_id != session.plugin_id || owner.app_id != session.app.id || owner.instance_id != session.instance_id { return ScopeCapture::Unscoped; }
    let Some(witness) = interaction.shell.docs.capture_native_window(&session.plugin_id, session.instance_id, &session.app.id, &session.view_state, window) else { return ScopeCapture::Unscoped };
    let binding = owner.native_blob_binding();
    let Some(channel) = interaction.shell.sync.sync_channel.as_ref() else { return ScopeCapture::Unscoped };
    let sources = semio_framework_blob_folder::capture_owned_blob_sources(&binding);
    let durable = std::sync::Arc::clone(&channel.native_blob_folders);
    ScopeCapture::Scoped(NativeWorldBlobScope { binding, witness, sources, durable })
}

fn scope_current<R: MailboxRuntime>(mailbox: &RuntimeMailbox<R>, fetch: &RendererAssetFetchOwner, scope: &NativeWorldBlobScope) -> Option<bool> {
    if !scope.witness.is_live() { return Some(false); }
    let RendererAssetFetchOwner::World { surface_token, .. } = fetch else { return Some(false) };
    let runtime = mailbox.0.try_lock().ok()?;
    let interaction = runtime.interaction()?;
    let Some(world) = interaction.shell.surfaces.world3d_states.get_token(*surface_token) else { return Some(false) };
    let Some(window) = world.session.window_instance_id.as_deref() else { return Some(false) };
    if !scope.witness.matches(&scope.binding.plugin_id, scope.binding.instance_id, &scope.binding.app_id, window) { return Some(false); }
    let Some(owner) = interaction.shell.sync.active_sync_owner() else { return Some(false) };
    Some(owner.plugin_id == scope.binding.plugin_id && owner.app_id == scope.binding.app_id && owner.instance_id == scope.binding.instance_id && owner.binding_generation == scope.binding.binding_generation && owner.actor_uri == scope.binding.actor_uri && owner.document_key == scope.binding.document_key)
}

async fn scope_is_current<R: MailboxRuntime>(mailbox: &RuntimeMailbox<R>, fetch: &RendererAssetFetchOwner, scope: Option<&NativeWorldBlobScope>) -> bool {
    let Some(scope) = scope else { return !mailbox.renderer_asset_cancelled(fetch) };
    loop {
        if mailbox.renderer_asset_cancelled(fetch) { return false; }
        if let Some(current) = scope_current(mailbox, fetch, scope) { return current; }
        semio_framework_async::yield_once().await;
    }
}

pub(super) async fn stream_native_byte_file<R: MailboxRuntime>(
    mailbox: &RuntimeMailbox<R>,
    fetch: &mut RendererAssetFetchOwner,
) -> Result<(), NativeAssetStreamFailure> {
    let file = parse_byte_file_url(fetch.url()).ok_or("invalid native byte-file URL")?;
    if file.byte_size > WORLD_ASSET_RESPONSE_BYTE_CAPACITY as u64 {
        return Err("native byte-file extent exceeded fixed credits".into());
    }
    let scope = loop {
        if mailbox.renderer_asset_cancelled(fetch) { return Err(NativeAssetStreamFailure::Cancelled); }
        match capture_scope(mailbox, fetch) {
            ScopeCapture::Busy => semio_framework_async::yield_once().await,
            ScopeCapture::Gone => return Err(NativeAssetStreamFailure::Cancelled),
            ScopeCapture::Unscoped => break None,
            ScopeCapture::Scoped(scope) => break Some(scope),
        }
    };
    let root = byte_link(&file).map_err(|_| "invalid native byte-file extent")?;
    let mut pending = vec![root];
    while let Some(link) = pending.pop() {
        if !scope_is_current(mailbox, fetch, scope.as_ref()).await { return Err(NativeAssetStreamFailure::Cancelled); }
        let captured = match &scope { Some(scope) => scope.sources.read_with_folders(&link.hash, &scope.durable), None => Ok(semio_framework_blob_folder::BlobRead::Pending) };
        let bytes = captured.and_then(|read| match read { semio_framework_blob_folder::BlobRead::Present(bytes) => Ok(bytes), semio_framework_blob_folder::BlobRead::Pending => guest_read_bounded(&link.hash) }).map_err(|error| NativeAssetStreamFailure::Unavailable {
            retryable: matches!(error, BlobError::Missing(_)),
            detail: error.to_string(),
        })?;
        let children = byte_links(&link, &bytes).map_err(|_| "native byte-file content does not match its tree link")?;
        if !scope_is_current(mailbox, fetch, scope.as_ref()).await { return Err(NativeAssetStreamFailure::Cancelled); }
        if matches!(link.kind, ByteTreeKind::Chunk { .. }) {
            for bytes in bytes.chunks(WORLD_ASSET_RESPONSE_PAGE_BYTES) {
                if !scope_is_current(mailbox, fetch, scope.as_ref()).await { return Err(NativeAssetStreamFailure::Cancelled); }
                let page = WorldAssetResponsePage::try_from_owned(bytes.to_vec()).map_err(|_| "native byte-file response page exceeded fixed credits")?;
                fetch.owner_mut().push_page(page).map_err(|_| "native byte-file response exceeded fixed credits")?;
                semio_framework_async::yield_once().await;
            }
        } else {
            pending.extend(children.into_iter().rev());
            semio_framework_async::yield_once().await;
        }
    }
    if !scope_is_current(mailbox, fetch, scope.as_ref()).await { return Err(NativeAssetStreamFailure::Cancelled); }
    if fetch.received_bytes() as u64 != file.byte_size { return Err("native byte-file response disagrees with its declared extent".into()); }
    Ok(())
}
