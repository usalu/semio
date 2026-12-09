//! 📦️ The stamp table in its binary layout: one record per folder sorted by path behind an offset table, so a reader finds a folder by binary search over the bytes it read in one go and decodes nothing it does not visit, and a writer copies the records of untouched folders as they are.
//!
//! Layout (little endian): `TST1`, `at` u64 (nanoseconds the table was written), `verified` u64 (milliseconds of the last pass that stat-ed every file), `count` u32, `count` u32 record offsets, then the records: path (u32 length, bytes), folder mtime u64 (0: too fresh to trust), folder count u32 and per folder (u16 length, name), file count u32 and per file (u16 length, name, mtime u64, size u64).
//!
//! @see ../../🧬️schema/🔣️.json (`TodoStamps`)

use std::path::Path;

const MAGIC: &[u8; 4] = b"TST1";
const HEADER: usize = 24;

pub(super) type FileStamp = (String, u64, u64);

pub(super) struct Table {
    bytes: Vec<u8>,
    count: usize,
    pub(super) at: u64,
    pub(super) verified: u64,
}

pub(super) struct Record<'a> {
    pub(super) mtime: u64,
    pub(super) dirs: Vec<&'a str>,
    pub(super) files: Vec<(&'a str, u64, u64)>,
    pub(super) start: usize,
    pub(super) end: usize,
}

pub(super) enum Entry {
    Kept(usize, usize),
    Fresh { mtime: u64, dirs: Vec<String>, files: Vec<FileStamp> },
}

fn number(bytes: &[u8], at: usize, size: usize) -> Option<u64> {
    let mut raw = [0u8; 8];
    raw[..size].copy_from_slice(bytes.get(at..at + size)?);
    Some(u64::from_le_bytes(raw))
}

fn text<'a>(bytes: &'a [u8], at: &mut usize, size: usize) -> Option<&'a str> {
    let length = number(bytes, *at, size)? as usize;
    let value = std::str::from_utf8(bytes.get(*at + size..*at + size + length)?).ok()?;
    *at += size + length;
    Some(value)
}

impl Table {
    pub(super) fn empty() -> Self { Self { bytes: Vec::new(), count: 0, at: 0, verified: 0 } }

    pub(super) fn len(&self) -> usize { self.count }

    pub(super) fn load(path: &Path) -> Option<Self> {
        let bytes = std::fs::read(path).ok()?;
        if bytes.len() < HEADER || &bytes[..4] != MAGIC { return None; }
        let count = number(&bytes, 20, 4)? as usize;
        if bytes.len() < HEADER + count * 4 { return None; }
        Some(Self { at: number(&bytes, 4, 8)?, verified: number(&bytes, 12, 8)?, count, bytes })
    }

    fn offset(&self, index: usize) -> usize { number(&self.bytes, HEADER + index * 4, 4).unwrap_or(0) as usize }

    fn path_at(&self, offset: usize) -> &[u8] {
        let length = number(&self.bytes, offset, 4).unwrap_or(0) as usize;
        self.bytes.get(offset + 4..offset + 4 + length).unwrap_or_default()
    }

    pub(super) fn find(&self, path: &str) -> Option<Record<'_>> {
        let (mut low, mut high) = (0, self.count);
        while low < high {
            let middle = (low + high) / 2;
            let offset = self.offset(middle);
            match self.path_at(offset).cmp(path.as_bytes()) {
                std::cmp::Ordering::Less => low = middle + 1,
                std::cmp::Ordering::Greater => high = middle,
                std::cmp::Ordering::Equal => return self.record(offset),
            }
        }
        None
    }

    fn record(&self, start: usize) -> Option<Record<'_>> {
        let bytes = &self.bytes;
        let mut at = start + 4 + number(bytes, start, 4)? as usize;
        let mtime = number(bytes, at, 8)?;
        at += 8;
        let dirs_count = number(bytes, at, 4)? as usize;
        at += 4;
        let mut dirs = Vec::with_capacity(dirs_count);
        for _ in 0..dirs_count { dirs.push(text(bytes, &mut at, 2)?); }
        let files_count = number(bytes, at, 4)? as usize;
        at += 4;
        let mut files = Vec::with_capacity(files_count);
        for _ in 0..files_count {
            let name = text(bytes, &mut at, 2)?;
            files.push((name, number(bytes, at, 8)?, number(bytes, at + 8, 8)?));
            at += 16;
        }
        Some(Record { mtime, dirs, files, start, end: at })
    }

    pub(super) fn raw(&self, start: usize, end: usize) -> &[u8] { &self.bytes[start..end] }
}

fn put(out: &mut Vec<u8>, value: u64, size: usize) { out.extend_from_slice(&value.to_le_bytes()[..size]); }

fn put_text(out: &mut Vec<u8>, value: &str, size: usize) {
    put(out, value.len() as u64, size);
    out.extend_from_slice(value.as_bytes());
}

/// 💾️ Writes the table of `folders` atomically; kept records are copied from `previous`.
pub(super) fn write(path: &Path, previous: &Table, at: u64, verified: u64, mut folders: Vec<(String, Entry)>) {
    folders.sort_unstable_by(|left, right| left.0.as_bytes().cmp(right.0.as_bytes()));
    let mut body = Vec::new();
    let mut offsets = Vec::with_capacity(folders.len());
    let base = HEADER + folders.len() * 4;
    for (name, entry) in &folders {
        offsets.push((base + body.len()) as u32);
        put_text(&mut body, name, 4);
        match entry {
            Entry::Kept(start, end) => {
                let raw = previous.raw(*start, *end);
                let skip = 4 + number(raw, 0, 4).unwrap_or(0) as usize;
                body.extend_from_slice(&raw[skip..]);
            }
            Entry::Fresh { mtime, dirs, files } => {
                put(&mut body, *mtime, 8);
                put(&mut body, dirs.len() as u64, 4);
                for dir in dirs { put_text(&mut body, dir, 2); }
                put(&mut body, files.len() as u64, 4);
                for (file, modified, size) in files {
                    put_text(&mut body, file, 2);
                    put(&mut body, *modified, 8);
                    put(&mut body, *size, 8);
                }
            }
        }
    }
    let mut out = Vec::with_capacity(base + body.len());
    out.extend_from_slice(MAGIC);
    put(&mut out, at, 8);
    put(&mut out, verified, 8);
    put(&mut out, folders.len() as u64, 4);
    for offset in offsets { put(&mut out, u64::from(offset), 4); }
    out.extend_from_slice(&body);
    if let Some(parent) = path.parent() { let _ = std::fs::create_dir_all(parent); }
    let staged = path.with_extension(format!("{}.tmp", std::process::id()));
    if std::fs::write(&staged, &out).is_err() || (std::fs::rename(&staged, path).is_err() && (std::fs::remove_file(path).is_err() || std::fs::rename(&staged, path).is_err())) {
        let _ = std::fs::remove_file(&staged);
    }
}
