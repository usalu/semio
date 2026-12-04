//! 🧊️ Reuses bounded physical fleet observations from machine-local slots.

use crate::journal_observations::{revision, Revision};
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const TRAILER: u64 = 64;

/// 🗂️ Opens the bounded local witness directory outside the shared source.
pub fn directory(path: &Path, store: &Path, slots: usize) -> Option<PathBuf> {
    let parent = fs::canonicalize(path.parent()?).ok()?;
    if parent.starts_with(fs::canonicalize(store).ok()?) { return None; }
    let root = parent.join(path.file_name()?);
    match fs::create_dir(&root) {
        Ok(()) => {},
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {},
        Err(_) => return None,
    }
    if root.to_str()?.encode_utf16().count() + 32 > 256 || !fs::symlink_metadata(&root).ok()?.is_dir() { return None; }
    let mut existing = 0;
    for entry in fs::read_dir(&root).ok()?.take(slots * 4 + 1).flatten() {
        let path = entry.path();
        let staging = path.file_name().and_then(|name| name.to_str()).and_then(|name| name.strip_suffix(".tmp"))
            .and_then(|base| base.split_once('.')).is_some_and(|(slot, pid)|
                slot.parse::<usize>().is_ok_and(|slot| slot < slots) && pid.parse::<u32>().is_ok_and(|pid| pid != 0));
        if staging && entry.file_type().ok()?.is_file()
            && entry.metadata().ok()?.modified().ok()?.elapsed().is_ok_and(|age| age.as_secs() > 60) {
            let _ = fs::remove_file(path);
        } else { existing += 1; }
    }
    (existing <= slots * 3).then_some(root)
}

fn source_tag(path: &Path, facts: &Revision) -> Option<String> {
    let canonical = path.to_str()?;
    let record = serde_json::to_vec(&(1, canonical, facts)).ok()?;
    Some(semio_framework_hash::sha256_hex(&record))
}

/// 🪪️ Returns a bounded regular file's strong physical revision as a source key.
pub fn stamp(physical: &Path, maximum: u64) -> io::Result<Option<String>> {
    let facts = match fs::symlink_metadata(physical) {
        Ok(facts) => facts,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    if !facts.is_file() || facts.len() > maximum { return Ok(None); }
    #[cfg(windows)]
    let opened = match File::open(physical) {
        Ok(file) => Some(file),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    #[cfg(not(windows))]
    let opened: Option<File> = None;
    Ok(revision(opened.as_ref(), &facts).and_then(|seen| source_tag(physical, &seen)))
}

/// 🪪️ Observes the same source identity from metadata obtained on the open descriptor.
pub fn descriptor_stamp(path: &Path, file: &File, facts: &Metadata) -> Option<String> {
    if !facts.is_file() { return None; }
    revision(Some(file), facts).and_then(|seen| source_tag(path, &seen))
}

fn read_witness(path: &Path, source: u64, identity: &str) -> Option<File> {
    let facts = fs::symlink_metadata(path).ok()?;
    if !facts.is_file() || facts.len() != source + TRAILER { return None; }
    let mut file = File::open(path).ok()?;
    if file.metadata().ok()?.len() != source + TRAILER { return None; }
    file.seek(SeekFrom::Start(source)).ok()?;
    let mut actual = [0; TRAILER as usize];
    file.read_exact(&mut actual).ok()?;
    if actual != identity.as_bytes() { return None; }
    file.seek(SeekFrom::Start(0)).ok()?;
    Some(file)
}

fn produce(physical: &Path, facts: &Metadata, original: &mut File, expected: &Revision, destination: &Path, identity: &str) -> io::Result<File> {
    let staging = destination.with_extension(format!("{}.tmp", std::process::id()));
    let mut copy = OpenOptions::new().create_new(true).write(true).open(&staging)?;
    let result = (|| {
        if revision(Some(original), &original.metadata()?).as_ref() != Some(expected) { return Err(io::Error::other("fleet file changed before read")); }
        if io::copy(&mut (&mut *original).take(facts.len()), &mut copy)? != facts.len() { return Err(io::Error::other("fleet file changed length")); }
        let after = fs::symlink_metadata(physical)?;
        #[cfg(windows)]
        let check = File::open(physical).ok();
        #[cfg(not(windows))]
        let check: Option<File> = None;
        if !after.is_file() || revision(check.as_ref(), &after).as_ref() != Some(expected)
            || revision(Some(original), &original.metadata()?).as_ref() != Some(expected) {
            return Err(io::Error::other("fleet file changed during read"));
        }
        copy.write_all(identity.as_bytes())?;
        drop(copy);
        fs::rename(&staging, destination)?;
        read_witness(destination, facts.len(), identity).ok_or_else(|| io::Error::other("fleet file witness was replaced"))
    })();
    if result.is_err() { let _ = fs::remove_file(staging); }
    result
}

/// 📄️ A physical file or a verified local copy with its source extent.
pub struct Observation { pub file: File, pub extent: Option<u64>, pub reused: bool }

/// 🧷️ Opens an unchanged witness or refreshes it from a bounded physical file.
pub fn open(physical: &Path, cache: Option<&Path>, slot: usize, maximum: u64) -> io::Result<Observation> {
    let physical_only = || File::open(physical).map(|file| Observation { file, extent: None, reused: false });
    let Some(cache) = cache else { return physical_only(); };
    let facts = fs::symlink_metadata(physical)?;
    if !facts.is_file() { return Err(io::Error::other("expected a physical fleet file")); }
    if facts.len() > maximum { return physical_only(); }
    #[cfg(windows)]
    let mut opened = Some(File::open(physical)?);
    #[cfg(not(windows))]
    let mut opened: Option<File> = None;
    let destination = cache.join(format!("{slot}.data"));
    let stamp = revision(opened.as_ref(), &facts).and_then(|seen| source_tag(physical, &seen).map(|key| (seen,key)));
    if let Some((_, identity)) = &stamp {
        if let Some(file) = read_witness(&destination, facts.len(), identity) { return Ok(Observation { file, extent: Some(facts.len()), reused: true }); }
    }
    let mut original = match opened.take() { Some(file) => file, None => File::open(physical)? };
    if let Some((seen, identity)) = stamp {
        if let Ok(file) = produce(physical, &facts, &mut original, &seen, &destination, &identity) {
            return Ok(Observation { file, extent: Some(facts.len()), reused: false });
        }
        original.seek(SeekFrom::Start(0))?;
    }
    Ok(Observation { file: original, extent: None, reused: false })
}
