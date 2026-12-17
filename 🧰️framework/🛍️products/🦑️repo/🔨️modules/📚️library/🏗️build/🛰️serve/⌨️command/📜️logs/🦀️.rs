//! 📜️ Reads the bounded tail of an established serve log and follows complete lines.

use super::{diagnostic, result, journal, message, policy_text, session_store, version, Phase, POLICY};
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::Duration;

const BLOCK: usize = 16 * 1024;

fn tail_start(file: &mut File, size: u64, lower: u64, mut lines: usize, cancelled: &dyn Fn() -> bool) -> io::Result<u64> {
    let mut block = [0; BLOCK];
    let mut end = size;
    while end > lower && lines != 0 && !cancelled() {
        let start = end.saturating_sub(BLOCK as u64).max(lower);
        file.seek(SeekFrom::Start(start))?;
        let bytes = &mut block[..(end - start) as usize];
        file.read_exact(bytes)?;
        for (index, byte) in bytes.iter().enumerate().rev() {
            let at = start + index as u64;
            if *byte == b'\n' && at + 1 != size {
                lines -= 1;
                if lines == 0 { return Ok(at + 1); }
            }
        }
        end = start;
    }
    Ok(lower)
}

fn emit(line: &[u8]) -> io::Result<()> {
    result(&String::from_utf8_lossy(line))
}

fn copy_follow(directory: &Path, file: &mut File, mut offset: u64, mut pending: Vec<u8>, limit: u64,
    cancelled: &dyn Fn() -> bool) -> io::Result<()> {
    let poll = Duration::from_millis(POLICY["pollMilliseconds"].as_u64().expect("serve poll interval"));
    let mut block = [0; BLOCK];
    while !cancelled() {
        let size = file.metadata()?.len();
        while offset < size && !cancelled() {
            let extent = (size - offset).min(BLOCK as u64) as usize;
            let read = file.read(&mut block[..extent])?;
            if read == 0 { break; }
            offset += read as u64;
            let mut chunks = block[..read].split_inclusive(|byte| *byte == b'\n');
            for chunk in &mut chunks {
                pending.extend_from_slice(chunk);
                if pending.last() == Some(&b'\n') {
                    pending.pop();
                    if !pending.is_empty() { emit(&pending)?; }
                    pending.clear();
                } else if pending.len() as u64 > limit {
                    return Err(io::Error::other("Serve log line exceeds the bounded extent"));
                }
            }
        }
        if cancelled() { break; }
        let terminal = journal::read(directory, session_store::now(), session_store::alive)
            .is_some_and(|record| matches!(record.phase, Phase::Failed | Phase::Stopped));
        if terminal && file.metadata()?.len() <= offset {
            if !pending.is_empty() { emit(&pending)?; }
            break;
        }
        std::thread::sleep(poll);
    }
    Ok(())
}

fn read_log(directory: &Path, file: &mut File, tail: usize, follow: bool, cancelled: &dyn Fn() -> bool) -> io::Result<()> {
    let size = file.metadata()?.len();
    let limit = POLICY["maximumLogBytes"].as_u64().expect("serve log limit");
    let lower = size.saturating_sub(limit);
    let start = tail_start(file, size, lower, tail, cancelled)?;
    if cancelled() || size == 0 && !follow { return Ok(()); }
    let cut = if start == lower && lower > 0 {
        file.seek(SeekFrom::Start(lower - 1))?;
        let mut previous = [0];
        file.read_exact(&mut previous)?;
        previous[0] != b'\n'
    } else { false };
    file.seek(SeekFrom::Start(start))?;
    let mut initial = Vec::new();
    (&mut *file).take(size - start).read_to_end(&mut initial)?;
    let offset = start + initial.len() as u64;
    let mut rows = initial.split(|byte| *byte == b'\n').peekable();
    if cut {
        rows.next();
        if rows.peek().is_none() { return Err(io::Error::other("Serve log line exceeds the bounded extent")); }
    }
    while let Some(row) = rows.next() {
        if cancelled() { return Ok(()); }
        if rows.peek().is_none() {
            if follow { return copy_follow(directory, file, offset, row.to_vec(), limit, cancelled); }
            if row.is_empty() { break; }
        }
        emit(row)?;
    }
    Ok(())
}

pub(super) fn run(directory: &Path, name: &str, count: usize, follow: bool, language: &str) -> io::Result<i32> {
    let Some(record) = journal::read(directory, session_store::now(), session_store::alive) else {
        diagnostic(&message(language, "unknown", &[("name", name)]))?;
        return Ok(1);
    };
    let path = record.log_file.as_deref().map_or_else(|| directory.join(policy_text("logFile")), PathBuf::from);
    let mut file = match fs::symlink_metadata(&path).and_then(|metadata| {
        if metadata.is_file() { File::open(&path) } else { Err(io::Error::other("Physical serve log required")) }
    }) {
        Ok(file) => file,
        Err(_) => {
            result(&message(language, "log.missing", &[("name", name)]))?;
            return Ok(1);
        }
    };
    let cancellation = version::observe_cancellation();
    let cancelled = || cancellation.as_ref().is_some_and(|check| check());
    match read_log(directory, &mut file, count, follow, &cancelled) {
        Ok(()) => Ok(0),
        Err(error) => { diagnostic(&error.to_string())?; Ok(1) }
    }
}
