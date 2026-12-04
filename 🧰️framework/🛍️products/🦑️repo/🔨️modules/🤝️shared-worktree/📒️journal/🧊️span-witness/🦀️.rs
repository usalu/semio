//! 🧊️ Reuses validated journal visits under exact physical segment revisions.

use crate::{physical_observations, store};
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub type Position = (u64, u64);

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Visit(pub String, pub u64, pub Position);

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Span {
    segments: Vec<String>,
    pub cursor: Position,
    pub visits: Vec<Visit>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    key: String,
    digest: String,
    body: String,
}

pub struct Witness<'a> {
    file: PathBuf,
    maximum: u64,
    maximum_segment: u64,
    maximum_segments: u64,
    policy: &'a str,
    segment_directory: &'a Path,
    start: Position,
    head: Position,
    last: u64,
}

impl<'a> Witness<'a> {
    /// 📌️ Identifies an exact range and the bounded local slot holding its observation.
    pub fn new(cache: &Path, slot: usize, maximum: u64, maximum_segment: u64, maximum_segments: u64, policy: &'a str, segment_directory: &'a Path, start: Position, head: Position, last: u64) -> Self {
        Self { file: cache.join(format!("{slot}.data")), maximum, maximum_segment, maximum_segments, policy, segment_directory, start, head, last }
    }

    fn key(&self) -> Option<String> {
        let serialized = serde_json::to_vec(&(1, self.segment_directory, self.start, self.head, self.last, self.policy)).ok()?;
        Some(semio_framework_hash::sha256_hex(&serialized))
    }

    fn segment_count(&self) -> Option<usize> {
        let count = self.last.checked_sub(self.start.0)?.checked_add(1)?;
        (count <= self.maximum_segments).then_some(count as usize)
    }

    fn revisions(&self) -> Option<Vec<String>> {
        self.segment_count()?;
        (self.start.0..=self.last).map(|segment| physical_observations::stamp(&self.segment_directory.join(format!("{segment:012}.jsonl")), self.maximum_segment).ok().flatten()).collect()
    }

    /// 🔎️ Replays a complete receipt only after matching every physical revision.
    fn load(&self) -> Option<Span> {
        if !fs::symlink_metadata(&self.file).ok()?.is_file() { return None; }
        let receipt: Receipt = serde_json::from_slice(&store::read_record(&self.file, self.maximum)?).ok()?;
        if receipt.key != self.key()? || semio_framework_hash::sha256_hex(receipt.body.as_bytes()) != receipt.digest { return None; }
        let span: Span = serde_json::from_str(&receipt.body).ok()?;
        (span.segments == self.revisions()? && span.cursor >= self.head.min((self.last.saturating_add(1), 0))).then_some(span)
    }

    fn save(&self, segments: Vec<String>, cursor: Position, visits: Vec<Visit>) {
        if cursor < self.head.min((self.last.saturating_add(1), 0)) || self.segment_count() != Some(segments.len()) { return; }
        let Ok(body) = serde_json::to_string(&Span { segments, cursor, visits }) else { return };
        if body.len() as u64 > self.maximum { return; }
        let Some(key) = self.key() else { return };
        let Ok(bytes) = serde_json::to_vec(&Receipt { key, digest: semio_framework_hash::sha256_hex(body.as_bytes()), body }) else { return };
        if bytes.len() as u64 > self.maximum { return; }
        let stage = self.file.with_extension(format!("{}.tmp", std::process::id()));
        let Ok(mut file) = OpenOptions::new().create_new(true).write(true).open(&stage) else { return };
        let written = file.write_all(&bytes).is_ok();
        drop(file);
        if !written || fs::rename(&stage, &self.file).is_err() { let _ = fs::remove_file(stage); }
    }
}

/// 🔄️ Streams the original scan or a receipt under the exact same visitor and cutoff rules.
pub fn visit_span(witness: Option<Witness<'_>>, scan: impl FnOnce(&mut dyn FnMut(String, u64, Position) -> io::Result<bool>, Option<&mut Vec<String>>) -> io::Result<Position>, mut visit: impl FnMut(String, u64, Position) -> io::Result<bool>) -> io::Result<Position> {
    let Some(witness) = witness.filter(|cache| cache.segment_count().is_some()) else { return scan(&mut visit,None) };
    if let Some(span) = witness.load() {
        for Visit(path, ms, end) in span.visits {
            if !visit(path, ms, end)? { return Ok(end); }
        }
        return Ok(span.cursor);
    }
    let mut budget = witness.maximum;
    let mut captured = Vec::new();
    let mut revisions = Vec::new();
    let mut complete = true;
    let cursor = scan(&mut |path, ms, end| {
        if let Some(next) = budget.checked_sub(path.len() as u64 + 64) {
            budget = next;
            if complete { captured.push(Visit(path.clone(), ms, end)); }
        } else {
            complete = false;
        }
        let keep = visit(path, ms, end)?;
        complete &= keep;
        Ok(keep)
    }, Some(&mut revisions))?;
    if complete { witness.save(revisions, cursor, captured); }
    Ok(cursor)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn an_unchanged_span_replays_and_a_new_source_revision_reads_again() {
        let parent = PathBuf::from(std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").expect("owned test artifact root"));
        let directory = parent.join(format!("span-{}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        let journal = directory.join("000000000000.jsonl");
        fs::write(&journal, b"old-name\n").unwrap();
        let scans = Cell::new(0);
        let read = || {
            let witness = Witness::new(&directory, 0, 8192, 8192, 32, "test-policy", &directory, (0,0), (0,9), 0);
            let mut observed = Vec::new();
            let result = visit_span(Some(witness), |visit, revisions| {
                scans.set(scans.get()+1);
                let source = fs::File::open(&journal)?;
                let stamp = physical_observations::descriptor_stamp(&journal, &source, &source.metadata()?);
                revisions.unwrap().extend(stamp);
                let content = fs::read_to_string(&journal)?;
                visit(content.trim_end().into(), 1796305200000, (0,9))?;
                Ok((0,9))
            }, |path, ms, end| { observed.push((path,ms,end)); Ok(true) }).unwrap();
            assert_eq!(result, (0,9));
            observed
        };
        assert_eq!(read(), vec![("old-name".into(),1796305200000,(0,9))]);
        assert_eq!(read()[0].0, "old-name");
        assert_eq!(scans.get(), 1);
        let modified = fs::metadata(&journal).unwrap().modified().unwrap();
        fs::write(&journal, b"new-name\n").unwrap();
        OpenOptions::new().write(true).open(&journal).unwrap().set_modified(modified).unwrap();
        assert_eq!(read()[0].0, "new-name");
        assert_eq!(scans.get(), 2);
        fs::remove_dir_all(directory).unwrap();
    }
}
