// DRAFT, never compiled. New file ✏️editor/🧰️kit/🫙️asset-reads: the one way readers (frame reload, Model and Frames
// windows, exports) get stored bytes.

/// 📖️ One asset's bytes as a reader sees them.
pub enum AssetBytes {
    Pending(BlobProgress),
    Ready(Vec<u8>),
    Missing(&'static str),
}

/// 📚️ The file reads under way, by root; owned by the reader across its steps.
#[derive(Default)]
pub struct AssetReads {
    reads: BTreeMap<String, BlobFileRead>,
}

/// 🌐️ The missing-content message of `locale`.
pub fn missing_text(locale: &str) -> &'static str {
    BLOB_MISSING_TEXT.iter().find(|(tag, _)| locale.starts_with(tag)).unwrap_or(&BLOB_MISSING_TEXT[0]).1
}

impl AssetReads {
    pub fn step(&mut self, blob: &BlobReference, mailbox: &BlobMailbox, waiter: Option<&BlobWaiter>, locale: &str) -> AssetBytes {
        let Some(file) = blob.file() else { return AssetBytes::Missing(missing_text(locale)) };
        let read = match self.reads.entry(blob.root.clone()) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => match BlobFileRead::new(&file) {
                Ok(read) => entry.insert(read),
                Err(_) => return AssetBytes::Missing(missing_text(locale)),
            },
        };
        let state = read.step(mailbox, waiter, BLOB_READ_AHEAD);
        if !matches!(state, BlobFileState::Pending(_)) {
            self.reads.remove(&blob.root);
        }
        match state {
            BlobFileState::Pending(progress) => AssetBytes::Pending(progress),
            BlobFileState::Ready(bytes) => AssetBytes::Ready(bytes),
            BlobFileState::Missing => AssetBytes::Missing(missing_text(locale)),
        }
    }
}
// Renders take the mailbox from `BlobScope::current()`; jobs from `ToolRunJobRequest::blobs` with `port.request_waker()`.
// No language is a default in the product: `missing_text` must be fed the view's locale, the first entry only covers tags
// outside en/de and should become the label system's choice when wired.
