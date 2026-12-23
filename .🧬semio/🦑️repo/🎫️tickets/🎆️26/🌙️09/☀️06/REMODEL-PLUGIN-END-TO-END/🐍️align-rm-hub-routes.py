"""🧭️ Aligns the hub routes of the frozen copy with its framework: takes the live guard and check-in sources and serves stored originals from pages, not from the unmounted payload stream."""
import pathlib, re, shutil, sys

live = pathlib.Path.cwd()
frozen = pathlib.Path.home() / ".rb/rm"
bootstrap = "🌎️hub/🏗️bootstrap"
socket = f"{bootstrap}/🔌️document-socket"

for path in (f"{socket}/🔒️member-query/🦀️.rs", f"{socket}/📦️original-upload/🦀️.rs", f"{socket}/🔒️original-query-evidence/🦀️.rs", f"{bootstrap}/📌️check-in/🦀️.rs"):
    shutil.copyfile(live / path, frozen / path)


def replace(value, old, new):
    if value.count(old) != 1:
        sys.exit(f"anchor {old[:60]!r} found {value.count(old)} times")
    return value.replace(old, new)


check_in = frozen / f"{bootstrap}/📌️check-in/🦀️.rs"
value = check_in.read_text()
value = replace(value, "    source: db::storage::DbIoPayloadSource,\n", "    bytes: Vec<u8>,\n")
start = value.index("        let mut source = state.db.storage().await.payload().await.open_payload_source(&address).await")
end = value.index("async fn bind_session_original(")
value = value[:start] + """        let mut pages = state.db.storage().await.payload().await.get(&address).await
            .map_err(|_| AuthorityError::Publication("document original payload is unavailable".into()))?;
        let length = pages.len();
        let admitted = async {
            context.checkpoint()?;
            if length as u64 > context.limits().max_operation_bytes {
                return Err(AuthorityError::ResourceLimit("original payload bytes"));
            }
            let mut bytes = Vec::with_capacity(length);
            let mut hasher = semio_framework_hash::Hasher::new();
            for index in 0..pages.page_count() {
                let Some(fragment) = pages.page(index) else { break };
                context.checkpoint()?;
                hasher.update(fragment);
                bytes.extend_from_slice(fragment);
                progress(bytes.len() as u64, length as u64);
                semio_framework_async::yield_once().await;
            }
            if bytes.len() != length || hasher.finalize().as_bytes() != &address.0 {
                return Err(AuthorityError::BlobIntegrity("document original source digest"));
            }
            drop(binding.revalidate(state, context).await?);
            Ok(bytes)
        }.await;
        while !pages.terminal_is_empty() {
            pages.close_step().map_err(|error| AuthorityError::Store(format!("original payload release failed: {error}")))?;
            semio_framework_async::yield_once().await;
        }
        Ok(Some(SessionOriginalSource { binding, bytes: admitted? }))
    }
}

impl SessionOriginalSource {
    pub(crate) fn length(&self) -> u64 {
        self.bytes.len() as u64
    }

    pub(crate) async fn read_page(&mut self, state: &HubState, offset: u64, length: u32, context: &OperationContext<'_>) -> Result<db::storage::DbIoPages, AuthorityError> {
        drop(self.binding.revalidate(state, context).await?);
        let unavailable = || AuthorityError::Publication("document original page is unavailable".into());
        let start = usize::try_from(offset).ok().filter(|start| *start <= self.bytes.len()).ok_or_else(unavailable)?;
        let end = self.bytes.len().min(start.saturating_add(length as usize));
        let mut pages = db::storage::db_io_copy_pages(&self.bytes[start..end]).map_err(|_| unavailable())?.await.map_err(|_| unavailable())?;
        if let Err(error) = self.binding.revalidate(state, context).await {
            while !pages.terminal_is_empty() {
                pages.close_step().map_err(|close| AuthorityError::Store(format!("original page release failed after {error}: {close}")))?;
                semio_framework_async::yield_once().await;
            }
            return Err(error);
        }
        Ok(pages)
    }

    pub(crate) async fn close(self) -> Result<(), db::DbError> {
        Ok(())
    }
}

""" + value[end:]
check_in.write_text(value)

blobs = frozen / f"{bootstrap}/🪞️pair-blobs/🦀️.rs"
value = blobs.read_text()
if "receive_http_blob_upload" not in value:
    blobs.write_text(replace(value, "pub use upload::BlobUpload;", "pub use upload::{receive_http_blob_upload, BlobUpload};"))

routes = frozen / f"{bootstrap}/🪞️pair-blobs/📨️routes/🦀️.rs"
value = routes.read_text()
value = replace(value, "db_io_payload_source_into_http_body, ", "")
start = value.index("    let storage = state.db.storage().await;\n    let payload = storage.payload().await;\n    let (length, body) = match")
end = value.index("    Ok(([", start)
value = value[:start] + """    let pages = state.db.storage().await.payload().await.get(&content_hash).await.map_err(|error| db_error_status(&error))?;
    let (length, body) = db_io_pages_into_http_body(&content_hash, pages).await.map_err(|error| db_error_status(&error))?;
""" + value[end:]
routes.write_text(value)

manifest = frozen / f"{bootstrap}/📨️document-routes/📦️packages/🦀️rust/Cargo.toml"
value = manifest.read_text()
if "\nsemio-framework-value = " not in value:
    value = replace(value, "\nsemio-framework-server = { workspace = true }", "\nsemio-framework-value = { workspace = true }\nsemio-framework-server = { workspace = true }")
    manifest.write_text(value)
print("aligned")
