//! 📦️ One stored root entry streams into the ordinary exclusive Save staging file.

use super::sink::{NativeDownloadSink, PreparedNativeDownload};
use semio_framework_deflate::zip_archive::stream::StoredZipStream;
use std::{io, path::Path};

pub(super) struct NativeStoredZipSink { zip: StoredZipStream, sink: NativeDownloadSink }

fn refusal() -> io::Error { io::Error::new(io::ErrorKind::InvalidData, "invalid stored ZIP output") }

impl NativeStoredZipSink {
    pub(super) fn create(destination: &Path, member: &str, content_bytes: u64) -> io::Result<Self> {
        if member.contains('/') || member.contains('\\') || member.is_empty() || member.len() > 256 { return Err(refusal()); }
        let extent = content_bytes.checked_add(114).and_then(|bytes| bytes.checked_add((member.len() as u64) * 2))
            .filter(|bytes| *bytes < u64::from(u32::MAX)).ok_or_else(refusal)?;
        let mut zip = StoredZipStream::default();
        let header = zip.begin_entry(member).map_err(|_| refusal())?;
        let mut sink = NativeDownloadSink::create(destination, extent)?;
        sink.write_page(&header)?;
        Ok(Self { zip, sink })
    }

    pub(super) fn write_page(&mut self, data: &[u8]) -> io::Result<()> {
        for chunk in data.chunks(StoredZipStream::MAXIMUM_CHUNK_BYTES) {
            let bytes = self.zip.write_chunk(chunk).map_err(|_| refusal())?;
            self.sink.write_page(&bytes)?;
        }
        Ok(())
    }

    pub(super) fn finish(mut self, current: &impl Fn() -> bool) -> io::Result<Option<PreparedNativeDownload>> {
        if !current() { self.sink.abort()?; return Ok(None); }
        let end = self.zip.end_entry().map_err(|_| refusal())?;
        self.sink.write_page(&end)?;
        loop {
            if !current() { self.sink.abort()?; return Ok(None); }
            let Some(bytes) = self.zip.finish_one().map_err(|_| refusal())? else { break };
            self.sink.write_page(&bytes)?;
        }
        if !current() { self.sink.abort()?; return Ok(None); }
        self.sink.prepare_checked().map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, sync::atomic::{AtomicU64, Ordering}};
    static NEXT: AtomicU64 = AtomicU64::new(1);

    #[test]
    fn exact_ifc_entries_commit_only_after_completion_and_cancel_keeps_destination() -> io::Result<()> {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/ifczip.json")).unwrap();
        let root = std::env::temp_dir().join(format!("semio-ifczip-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&root)?;
        let result = (|| {
            for row in cases.as_array().unwrap() {
                let destination = root.join(row["destination"].as_str().unwrap());
                let member = row["member"].as_str().unwrap();
                let body = row["body"].as_str().unwrap().as_bytes();
                let hex = row["archiveHex"].as_str().unwrap().as_bytes();
                let expected: Vec<u8> = hex.chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect();
                fs::write(&destination, b"old")?;
                let mut cancelled = NativeStoredZipSink::create(&destination, member, body.len() as u64)?;
                cancelled.write_page(body)?;
                assert!(cancelled.finish(&|| false)?.is_none());
                assert_eq!(fs::read(&destination)?, b"old");
                let mut writer = NativeStoredZipSink::create(&destination, member, body.len() as u64)?;
                for chunk in body.chunks(5) { writer.write_page(chunk)?; }
                let ready = writer.finish(&|| true)?.expect("complete ZIP");
                assert_eq!(fs::read(&destination)?, b"old");
                ready.commit_checked()?;
                assert_eq!(fs::read(&destination)?, expected);
            }
            assert!(NativeStoredZipSink::create(&root.join("bad.ifczip"), "../bad.ifc", 1).is_err());
            assert_eq!(fs::read_dir(&root)?.count(), cases.as_array().unwrap().len());
            Ok(())
        })();
        fs::remove_dir_all(&root)?;
        result
    }
}
