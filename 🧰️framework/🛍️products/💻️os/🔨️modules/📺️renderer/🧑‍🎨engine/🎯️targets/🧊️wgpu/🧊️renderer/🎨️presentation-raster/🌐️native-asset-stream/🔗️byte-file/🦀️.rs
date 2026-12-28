//! 🔗️ Pages a canonical stored byte file through the native World asset response.
use super::*;
use replication::{byte_link, byte_links, parse_byte_file_url, ByteTreeKind};
use semio_framework_blob_folder::{guest_read_bounded, BlobError};

pub(super) async fn stream_native_byte_file<R: MailboxRuntime>(
    mailbox: &RuntimeMailbox<R>,
    fetch: &mut RendererAssetFetchOwner,
) -> Result<(), NativeAssetStreamFailure> {
    let file = parse_byte_file_url(fetch.url()).ok_or("invalid native byte-file URL")?;
    if file.byte_size > WORLD_ASSET_RESPONSE_BYTE_CAPACITY as u64 {
        return Err("native byte-file extent exceeded fixed credits".into());
    }
    let root = byte_link(&file).map_err(|_| "invalid native byte-file extent")?;
    let mut pending = vec![root];
    while let Some(link) = pending.pop() {
        if mailbox.renderer_asset_cancelled(fetch) { return Err(NativeAssetStreamFailure::Cancelled); }
        let bytes = guest_read_bounded(&link.hash).map_err(|error| NativeAssetStreamFailure::Unavailable {
            retryable: matches!(error, BlobError::Missing(_)),
            detail: error.to_string(),
        })?;
        let children = byte_links(&link, &bytes).map_err(|_| "native byte-file content does not match its tree link")?;
        if mailbox.renderer_asset_cancelled(fetch) { return Err(NativeAssetStreamFailure::Cancelled); }
        if matches!(link.kind, ByteTreeKind::Chunk { .. }) {
            for bytes in bytes.chunks(WORLD_ASSET_RESPONSE_PAGE_BYTES) {
                if mailbox.renderer_asset_cancelled(fetch) { return Err(NativeAssetStreamFailure::Cancelled); }
                let page = WorldAssetResponsePage::try_from_owned(bytes.to_vec()).map_err(|_| "native byte-file response page exceeded fixed credits")?;
                fetch.owner_mut().push_page(page).map_err(|_| "native byte-file response exceeded fixed credits")?;
                semio_framework_async::yield_once().await;
            }
        } else {
            pending.extend(children.into_iter().rev());
            semio_framework_async::yield_once().await;
        }
    }
    if mailbox.renderer_asset_cancelled(fetch) { return Err(NativeAssetStreamFailure::Cancelled); }
    if fetch.received_bytes() as u64 != file.byte_size { return Err("native byte-file response disagrees with its declared extent".into()); }
    Ok(())
}
