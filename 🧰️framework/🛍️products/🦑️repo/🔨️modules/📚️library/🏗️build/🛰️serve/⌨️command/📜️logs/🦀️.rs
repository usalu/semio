//! 📜️ Reads the bounded tail of an established serve log and follows complete lines.

use super::{diagnostic, result, journal, journal_unavailable, message, policy_text, session_store, unknown, version, Phase, POLICY};
use semio_framework_filesystem_workspace::{ObservedDirectory, OpenedFile};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::Path;
use std::time::Duration;

const BLOCK: usize = 16 * 1024;

fn tail_start(file: &mut OpenedFile, size: u64, lower: u64, mut lines: usize, cancelled: &dyn Fn() -> bool) -> io::Result<u64> {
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

fn copy_follow(watch: &mut journal::Watch, file: &mut OpenedFile, mut offset: u64, mut pending: Vec<u8>, limit: u64,
    cancelled: &dyn Fn() -> bool) -> io::Result<()> {
    let poll = Duration::from_millis(POLICY["pollMilliseconds"].as_u64().expect("serve poll interval"));
    let mut block = [0; BLOCK];
    while !cancelled() {
        let size = file.byte_len()?;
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
        let terminal = watch.observe(session_store::now(), session_store::alive, cancelled)?
            .is_some_and(|record| matches!(record.phase(), Phase::Failed | Phase::Stopped));
        if terminal && file.byte_len()? <= offset {
            if !pending.is_empty() { emit(&pending)?; }
            break;
        }
        std::thread::sleep(poll);
    }
    Ok(())
}

fn stream_tail(mut stream: impl BufRead, cut: bool, cancelled: &dyn Fn() -> bool,
    mut write: impl FnMut(&[u8]) -> io::Result<()>) -> io::Result<(u64, Vec<u8>)> {
    let mut consumed = 0;
    if cut {
        loop {
            if cancelled() { return Ok((consumed, Vec::new())); }
            let bytes = stream.fill_buf()?;
            if bytes.is_empty() { return Err(io::Error::other("Serve log line exceeds the bounded extent")); }
            let newline = bytes.iter().position(|byte| *byte == b'\n');
            let count = newline.map_or(bytes.len(), |index| index + 1);
            stream.consume(count);
            consumed += count as u64;
            if newline.is_some() { break; }
        }
    }
    let mut pending = Vec::new();
    while !cancelled() {
        consumed += stream.read_until(b'\n', &mut pending)? as u64;
        if pending.last() != Some(&b'\n') { break; }
        pending.pop();
        write(&pending)?;
        pending.clear();
    }
    Ok((consumed, pending))
}

fn read_log(watch: &mut journal::Watch, file: &mut OpenedFile, tail: usize, follow: bool, cancelled: &dyn Fn() -> bool) -> io::Result<()> {
    let size = file.byte_len()?;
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
    let stream = BufReader::with_capacity(BLOCK, (&mut *file).take(size - start));
    let (consumed, mut pending) = stream_tail(stream, cut, cancelled, emit)?;
    if cancelled() { return Ok(()); }
    if follow {
        if pending.capacity() > BLOCK && pending.len() <= BLOCK { pending = pending.to_vec(); }
        copy_follow(watch, file, start + consumed, pending, limit, cancelled)
    } else if pending.is_empty() {
        Ok(())
    } else {
        emit(&pending)
    }
}

pub(super) fn run(directory: &Path, name: &str, count: usize, follow: bool, language: &str) -> io::Result<i32> {
    let Ok(held) = ObservedDirectory::open(directory) else { return unknown(name, language); };
    let mut watch = journal::Watch::new(held);
    let cancellation = version::observe_cancellation();
    let cancelled = || cancellation.as_ref().is_some_and(|check| check());
    match watch.observe(session_store::now(), session_store::alive, &cancelled) {
        Ok(Some(_)) => (),
        Ok(None) => return unknown(name, language),
        Err(error) if error.kind() == io::ErrorKind::Interrupted && cancelled() => return Ok(0),
        Err(_) => return journal_unavailable(name, language),
    }
    let Some(mut file) = watch.held().open_file(policy_text("logFile")).ok().flatten() else {
        result(&message(language, "log.missing", &[("name", name)]))?;
        return Ok(1);
    };
    match read_log(&mut watch, &mut file, count, follow, &cancelled) {
        Ok(()) => Ok(0),
        Err(error) if error.kind() == io::ErrorKind::Interrupted && cancelled() => Ok(0),
        Err(error) => { diagnostic(&error.to_string())?; Ok(1) }
    }
}

#[cfg(test)]
#[test]
fn streams_initial_tail_without_retaining_omitted_rows() {
    use serde_json::Value;
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/logs.json")).unwrap();
    for row in fixture["stream"].as_array().unwrap() {
        let input = row["input"].as_str().unwrap();
        let reader = BufReader::with_capacity(2, input.as_bytes());
        let mut lines = Vec::new();
        let actual = stream_tail(reader, row["cut"].as_bool().unwrap(), &|| false, |line| {
            lines.push(String::from_utf8_lossy(line).into_owned());
            Ok(())
        });
        if row["refused"] == true {
            assert!(actual.is_err());
            assert!(lines.is_empty());
            continue;
        }
        let (consumed, pending) = actual.unwrap();
        assert_eq!(consumed, input.len() as u64);
        assert_eq!(serde_json::json!(lines), row["complete"]);
        assert_eq!(pending, row["pending"].as_str().unwrap().as_bytes());
    }
}
