//! 📦️ Frames a portable snapshot and the exact authenticated folder closure.
use super::native_snapshot_scope::{ArchivePlanTurn, NativeArchivePlan, Refusal, Root, digest};
use semio_os_store_sync_native::{BlobClosureImportProgress, BlobClosureRef, FolderEventLogStorage};
use std::collections::BTreeSet;
use std::io::{self, ErrorKind, Read, Seek, SeekFrom, Write};
use std::ops::Range;

const HEADER: u64 = 24;
const EMPTY_CLOSURE: &[u8; 12] = b"SEMIOBP1\0\0\0\0";
const MAX_ARCHIVE: u64 = semio_os_kernel::DOCUMENT_ARCHIVE_MAXIMUM_BYTES as u64;

fn invalid() -> io::Error { io::Error::new(ErrorKind::InvalidData, "invalid portable Draw archive extent or reference") }

/// 🧾️ Decodes the original paired SBR1 roster before any folder or page is opened.
pub fn decode_roster(bytes: &[u8]) -> io::Result<Vec<Root>> {
    if bytes.len() < 6 || &bytes[..4] != b"SBR1" { return Err(invalid()); }
    let count = u16::from_be_bytes(bytes[4..6].try_into().unwrap()) as usize;
    if count > 1024 || bytes.len() != 6 + count * 38 { return Err(invalid()); }
    let mut roots = Vec::with_capacity(count);
    let mut seen = BTreeSet::new();
    for row in bytes[6..].chunks_exact(38) {
        let root = Root { digest: row[..32].try_into().unwrap(),
            size: u32::from_be_bytes(row[32..36].try_into().unwrap()).into(),
            pages: u16::from_be_bytes(row[36..38].try_into().unwrap()).into() };
        if !root.valid() || !seen.insert(root.digest) { return Err(invalid()); }
        roots.push(root);
    }
    Ok(roots)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortableRanges { pub canonical: Range<u64>, pub closure: Range<u64> }

impl PortableRanges {
    pub fn from_header(bytes: &[u8; HEADER as usize], extent: u64) -> io::Result<Self> {
        if &bytes[..8] != b"SEMIOAP1" { return Err(invalid()); }
        let canonical = u64::from_be_bytes(bytes[8..16].try_into().unwrap());
        let closure = u64::from_be_bytes(bytes[16..24].try_into().unwrap());
        let split = HEADER.checked_add(canonical).ok_or_else(invalid)?;
        if canonical == 0 || canonical > MAX_ARCHIVE || closure < 12 || split.checked_add(closure) != Some(extent) {
            return Err(invalid());
        }
        Ok(Self { canonical: HEADER..split, closure: split..extent })
    }
}

/// 🪟️ Lends only the selected archive section of the original owned source.
pub struct ArchiveWindow<'a, R> { inner: &'a mut R, range: Range<u64>, position: u64 }

impl<'a, R> ArchiveWindow<'a, R> {
    pub fn new(inner: &'a mut R, range: Range<u64>) -> io::Result<Self> {
        if range.end < range.start { return Err(invalid()); }
        Ok(Self { inner, range, position: 0 })
    }

    fn extent(&self) -> u64 { self.range.end - self.range.start }
}

impl<R: Read + Seek> Read for ArchiveWindow<'_, R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let remain = self.extent() - self.position;
        let size = usize::try_from(remain.min(out.len() as u64)).map_err(|_| invalid())?;
        if size == 0 { return Ok(0); }
        self.inner.seek(SeekFrom::Start(self.range.start + self.position))?;
        let read = self.inner.read(&mut out[..size])?;
        self.position += read as u64;
        Ok(read)
    }
}

impl<R: Read + Seek> Seek for ArchiveWindow<'_, R> {
    fn seek(&mut self, direction: SeekFrom) -> io::Result<u64> {
        let extent = self.extent();
        let wanted = match direction {
            SeekFrom::Start(position) => Some(position),
            SeekFrom::End(delta) => extent.checked_add_signed(delta),
            SeekFrom::Current(delta) => self.position.checked_add_signed(delta),
        };
        let position = wanted.filter(|position| *position <= extent).ok_or_else(invalid)?;
        self.position = position;
        Ok(position)
    }
}

fn references(roots: &[Root]) -> io::Result<(Vec<String>, u64)> {
    if roots.len() > 1024 { return Err(invalid()); }
    let mut digests = Vec::with_capacity(roots.len());
    let mut seen = BTreeSet::new();
    let mut extent = 12u64;
    for root in roots {
        if !root.valid() || !seen.insert(root.digest) { return Err(invalid()); }
        extent = extent.checked_add(76 + u64::from(root.pages) * 60 + root.size).ok_or_else(invalid)?;
        digests.push(semio_framework_hash::hex_lower(&root.digest));
    }
    Ok((digests, extent))
}

fn borrowed_roots<'a>(roots: &[Root], digests: &'a [String]) -> Vec<BlobClosureRef<'a>> {
    roots.iter().zip(digests).map(|(root, digest)| BlobClosureRef {
        root: digest, size: root.size, pages: root.pages,
    }).collect()
}

fn cancelled_error(cancelled: &impl Fn() -> bool) -> io::Result<()> {
    if cancelled() { Err(io::Error::from(ErrorKind::Interrupted)) } else { Ok(()) }
}

struct ProgressSink<'a, W, C, P> { inner: &'a mut W, cancelled: &'a C, progress: &'a mut P, at: u64, total: u64 }

impl<W: Write, C: Fn() -> bool, P: FnMut(u64,u64)> Write for ProgressSink<'_, W, C, P> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        cancelled_error(self.cancelled)?;
        let written = self.inner.write(bytes)?;
        self.at += written as u64;
        (self.progress)(self.at, self.total);
        Ok(written)
    }
    fn flush(&mut self) -> io::Result<()> { self.inner.flush() }
}

fn total_extent(size: u64, closure: u64) -> io::Result<u64> {
    if size == 0 || size > MAX_ARCHIVE { return Err(invalid()); }
    HEADER.checked_add(size).and_then(|total| total.checked_add(closure)).ok_or_else(invalid)
}

/// 📏️ Quotes the exact portable container size for an atomic destination.
pub fn extent(canonical_len: usize, roots: &[Root]) -> io::Result<u64> {
    total_extent(canonical_len as u64, references(roots)?.1)
}

/// 📤️ Writes the exact canonical archive and its authenticated page closure to caller-owned staging.
pub fn write(
    canonical: &[u8], roots: &[Root], folder: &FolderEventLogStorage, sink: &mut impl Write,
    cancelled: &impl Fn() -> bool, progress: &mut impl FnMut(u64,u64),
) -> io::Result<()> {
    let size = canonical.len() as u64;
    let (digests, closure) = references(roots)?;
    let references = borrowed_roots(roots, &digests);
    let total = total_extent(size, closure)?;
    let mut output = ProgressSink { inner: sink, cancelled, progress, at: 0, total };
    let mut header = [0; HEADER as usize];
    header[..8].copy_from_slice(b"SEMIOAP1");
    header[8..16].copy_from_slice(&size.to_be_bytes());
    header[16..24].copy_from_slice(&closure.to_be_bytes());
    output.write_all(&header)?;
    for chunk in canonical.chunks(65_536) { output.write_all(chunk)?; }
    if roots.is_empty() { output.write_all(EMPTY_CLOSURE)?; }
    else { folder.write_blob_closure(&references, &mut output, cancelled, &mut |_| {})?; }
    if output.at != total { return Err(invalid()); }
    cancelled_error(cancelled)
}

/// 📥️ Restores only the exact closure selected by the authenticated canonical archive.
pub async fn restore<R: Read + Seek>(
    source: &mut R, ranges: PortableRanges, roots: &[Root], folder: &FolderEventLogStorage,
    cancelled: &impl Fn() -> bool, progress: &mut impl FnMut(BlobClosureImportProgress),
) -> io::Result<()> {
    let (digests, extent) = references(roots)?;
    if ranges.closure.end.checked_sub(ranges.closure.start) != Some(extent) { return Err(invalid()); }
    let references = borrowed_roots(roots, &digests);
    let mut closure = ArchiveWindow::new(source, ranges.closure)?;
    if roots.is_empty() {
        cancelled_error(cancelled)?;
        let mut bytes = [0; 12];
        closure.read_exact(&mut bytes)?;
        if &bytes != EMPTY_CLOSURE { return Err(invalid()); }
        return cancelled_error(cancelled);
    }
    folder.read_blob_closure(&mut closure, &references, cancelled, progress, &mut |_, _, _| {}).await
}

/// 📎️ Holds one selected portable source and the original guest load that may use it.
pub struct PortableImport<R> {
    source: ArchiveSource<R>,
    plan: NativeArchivePlan,
    folder: std::sync::Arc<FolderEventLogStorage>,
    reader: Option<semio_os_store_sync_native::lifted_sync::NativeFolderBlobReader>,
}

enum ArchiveSource<R> {
    Selected { bytes: R, canonical: Range<u64>, portable: Option<PortableRanges> },
    Kept,
}

fn plan_refusal(refusal: Refusal) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, format!("portable archive plan refused: {refusal:?}"))
}

impl<R: Read + Seek> PortableImport<R> {
    pub fn open(mut source: R, operation: u64, folder: std::sync::Arc<FolderEventLogStorage>) -> io::Result<Self> {
        let extent = source.seek(SeekFrom::End(0))?;
        source.seek(SeekFrom::Start(0))?;
        let mut header = [0; HEADER as usize];
        let portable = if extent >= 8 {
            source.read_exact(&mut header[..8])?;
            if &header[..8] == b"SEMIOAP1" {
                source.read_exact(&mut header[8..])?;
                Some(PortableRanges::from_header(&header, extent)?)
            } else { None }
        } else { None };
        let canonical = match &portable {
            Some(ranges) => ranges.canonical.clone(),
            None if (1..=MAX_ARCHIVE).contains(&extent) => 0..extent,
            None => return Err(invalid()),
        };
        let source = ArchiveSource::Selected { bytes: source, canonical, portable };
        Self::new(source, operation, folder)
    }

    pub(super) fn kept(operation: u64, folder: std::sync::Arc<FolderEventLogStorage>) -> io::Result<Self> {
        Self::new(ArchiveSource::Kept, operation, folder)
    }

    fn new(source: ArchiveSource<R>, operation: u64, folder: std::sync::Arc<FolderEventLogStorage>) -> io::Result<Self> {
        Ok(Self { source, plan: NativeArchivePlan::new(operation).map_err(plan_refusal)?, folder, reader: None })
    }

    pub fn read_canonical(
        &mut self, cancelled: &impl Fn() -> bool, progress: &mut impl FnMut(u64,u64),
    ) -> io::Result<Vec<u8>> {
        let ArchiveSource::Selected { bytes, canonical, .. } = &mut self.source else { return Err(invalid()) };
        let mut input = ArchiveWindow::new(bytes, canonical.clone())?;
        let extent = input.extent();
        let size = usize::try_from(extent).map_err(|_| invalid())?;
        let mut bytes = Vec::new();
        cancelled_error(cancelled)?;
        bytes.try_reserve_exact(size).map_err(io::Error::other)?;
        let mut chunk = [0; 4096];
        while bytes.len() < size {
            cancelled_error(cancelled)?;
            let count = (size - bytes.len()).min(chunk.len());
            input.read_exact(&mut chunk[..count])?;
            bytes.extend_from_slice(&chunk[..count]);
            progress(bytes.len() as u64, extent);
        }
        cancelled_error(cancelled)?;
        Ok(bytes)
    }

    pub async fn accept_plan(
        &mut self, packet: &str, cancelled: &impl Fn() -> bool,
        progress: &mut impl FnMut(BlobClosureImportProgress),
    ) -> io::Result<()> {
        cancelled_error(cancelled)?;
        if let ArchivePlanTurn::Verify(roots) = self.plan.accept(packet).map_err(plan_refusal)? {
            match &mut self.source {
                ArchiveSource::Selected { bytes, portable: Some(ranges), .. } => {
                    restore(bytes, ranges.clone(), roots, &self.folder, cancelled, progress).await?;
                }
                ArchiveSource::Selected { portable: None, .. } if !roots.is_empty() => return Err(invalid()),
                _ => {}
            }
            cancelled_error(cancelled)?;
            self.plan.verified();
        }
        Ok(())
    }

    pub fn read_page(
        &mut self, hash: &str, cancelled: &impl Fn() -> bool,
    ) -> io::Result<Vec<u8>> {
        cancelled_error(cancelled)?;
        let request = self.plan.begin(digest(hash).map_err(plan_refusal)?).map_err(plan_refusal)?;
        let result = (|| {
            if self.reader.is_none() {
                self.reader = Some(self.folder.open_blob_reader(cancelled, &mut |_| {})?);
            }
            let mut bytes = vec![0; request.extent()];
            let length = self.reader.as_mut().unwrap().read_page(hash, &mut bytes, cancelled)?
                .ok_or_else(|| io::Error::from(ErrorKind::NotFound))?;
            bytes.truncate(length);
            cancelled_error(cancelled)?;
            let receipt = request.verify(&bytes).map_err(plan_refusal)?;
            Ok((bytes, receipt))
        })();
        match result {
            Ok((bytes, receipt)) => {
                self.plan.finish(request, Some(receipt)).map_err(plan_refusal)?;
                Ok(bytes)
            }
            Err(error) => {
                self.plan.finish(request, None).map_err(plan_refusal)?;
                Err(error)
            }
        }
    }

    pub async fn reply(
        &mut self, effect: semio_framework::kernel::Effect, cancelled: &impl Fn() -> bool,
        progress: &mut impl FnMut(BlobClosureImportProgress), fault: impl FnOnce(io::Error) -> Vec<u8>,
    ) -> Result<semio_framework::kernel::Event, semio_framework::kernel::Effect> {
        use semio_framework::kernel::{Effect, Event, RequestOutcome};
        let (req, result) = match effect {
            Effect::InvokeExtension { req, extension_id, capability, request_json, .. }
                if extension_id == "semio.framework" && capability == "document-archive.blob-plan" =>
                (req, self.accept_plan(&request_json, cancelled, progress).await.map(|_| Vec::new())),
            Effect::BlobLoad { req, hash } => (req, self.read_page(&hash, cancelled)),
            other => return Err(other),
        };
        let result = match result {
            Ok(bytes) => RequestOutcome::Ok(bytes),
            Err(error) => RequestOutcome::Err(fault(error)),
        };
        Ok(Event::Completed { req, result })
    }

    pub fn has_closure(&self) -> bool {
        matches!(self.source, ArchiveSource::Selected { portable: Some(_), .. })
    }

    pub fn requires_completion(&self) -> bool { self.has_closure() || self.plan.observed() }

    pub fn roots(&self) -> Option<&[Root]> { self.plan.complete_roots() }
}
