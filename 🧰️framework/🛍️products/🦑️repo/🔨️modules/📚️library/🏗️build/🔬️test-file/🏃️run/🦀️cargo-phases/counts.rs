//! 📬 Owns bounded Cargo harness counts and the private structured worker verdict.

use serde::Serialize;
use serde_json::Value;
use std::{fs::{File, OpenOptions}, path::Path};

pub(super) fn port() -> &'static Value { &super::SCHEMA["definitions"]["VerdictPort"]["const"] }

#[derive(Clone, Copy, Serialize)]
pub(super) struct Counts {
    pass: u64,
    fail: u64,
}

impl Counts {
    fn parse(line: &[u8]) -> Option<Self> {
        let line = std::str::from_utf8(line).ok()?;
        let limit = port()["maximumLineCharacters"].as_u64()? as usize;
        if line.encode_utf16().take(limit + 1).count() > limit { return None; }
        let (status, numbers) = line.strip_prefix("test result: ")?.split_once(". ")?;
        if status.is_empty() || !status.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_') { return None; }
        let (pass, failed) = numbers.split_once(" passed; ")?;
        let (fail, _) = failed.split_once(" failed;")?;
        let number = |word: &str| {
            word.bytes().all(|byte| byte.is_ascii_digit()).then(|| word.parse::<u64>().ok()).flatten()
        };
        Some(Self { pass: number(pass)?, fail: number(fail)? })
    }

    pub(super) fn observe(counts: &mut Option<Self>, line: &[u8]) {
        let Some(row) = Self::parse(line) else { return; };
        let current = counts.get_or_insert(Self { pass: 0, fail: 0 });
        const MAXIMUM: u64 = 9_007_199_254_740_991;
        current.pass = current.pass.saturating_add(row.pass).min(MAXIMUM);
        current.fail = current.fail.saturating_add(row.fail).min(MAXIMUM);
    }
}

#[derive(Serialize)]
pub(super) struct Verdict {
    pub version: u8,
    pub counts: Option<Counts>,
}

pub(super) fn open_verdict(path: &Path) -> Option<File> {
    if !path.is_absolute() || path.as_os_str().to_str()?.encode_utf16().count() > 256 { return None; }
    let directory = path.parent()?.canonicalize().ok()?;
    let owner = Path::new(&std::env::var_os("SEMIO_TEST_ARTIFACT_DIR")?).canonicalize().ok()?;
    let filename = port()["filename"].as_str()?;
    if directory.parent() != Some(&owner) || path.file_name()? != filename
        || !directory.file_name()?.to_str()?.starts_with(port()["directoryPrefix"].as_str()?) {
        return None;
    }
    OpenOptions::new().write(true).create_new(true).open(directory.join(filename)).ok()
}
