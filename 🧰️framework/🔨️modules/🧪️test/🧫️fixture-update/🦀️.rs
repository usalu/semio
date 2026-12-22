//! 🧫️ Fixture update mode for Rust tests: a normal run compares a test output with its committed fixture and panics with a diff, only the one switch (`SEMIO_FIXTURES_UPDATE=1`) writes it.
//!
//! Add the crate `semio-framework-test-fixture-update` (`./📦️packages/🦀️rust`) as a `[dev-dependencies]` entry of the tests that hold fixtures and call `semio_framework_test_fixture_update::expect_fixture`.
//!
//! @see ./🔣️.json
//! @see ./README.md

use std::path::Path;

const SCHEMA: &str = include_str!("🔣️.json");
const TEXTS: &str = include_str!("📖️texts/🔣️.json");

/// 🚦️ How a run treats fixtures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixtureMode {
    /// A fixture that would change fails the test; nothing is written.
    Normal,
    /// A differing or missing fixture is written.
    Update,
}

/// 🏁️ What the update mode did with one fixture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixtureOutcome {
    /// The fixture already held the bytes.
    Same,
    /// The fixture was created or rewritten.
    Written,
}

/// 🔺️ Why a normal run refused a fixture.
///
/// @see ./🔣️.json `definitions.Mismatch`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixtureMismatch {
    /// The fixture path as the test named it.
    pub path: String,
    /// `missing` or `changed`.
    pub kind: &'static str,
    /// Size of the committed fixture.
    pub expected_bytes: Option<usize>,
    /// Size of the test output.
    pub actual_bytes: usize,
    /// Lines of the committed fixture.
    pub expected_lines: Option<usize>,
    /// Lines of the test output.
    pub actual_lines: usize,
    /// First 12 hex digits of the committed fixture's SHA-256.
    pub expected_sha256: Option<String>,
    /// First 12 hex digits of the test output's SHA-256.
    pub actual_sha256: String,
    /// First differing line, counted from 1.
    pub line: Option<usize>,
    /// That line of the committed fixture.
    pub expected_line: Option<String>,
    /// That line of the test output.
    pub actual_line: Option<String>,
}

fn schema() -> serde_json::Value {
    serde_json::from_str(SCHEMA).expect("the fixture update schema is JSON")
}

fn switch() -> (String, String, usize) {
    let document = schema();
    let value = &document["definitions"]["Switch"]["const"];
    (value["environment"].as_str().expect("switch environment").to_owned(), value["enabled"].as_str().expect("switch enabled").to_owned(), usize::try_from(value["excerptCharacters"].as_u64().expect("excerpt bound")).expect("excerpt bound fits"))
}

/// 🚦️ The mode of a run from the value of the one switch (`None`: unset).
#[must_use]
pub fn fixture_mode_of(value: Option<&str>) -> FixtureMode {
    if value == Some(switch().1.as_str()) { FixtureMode::Update } else { FixtureMode::Normal }
}

/// 🚦️ The mode of this process: `Update` only when the one switch holds exactly its enabled value.
#[must_use]
pub fn fixture_mode() -> FixtureMode {
    fixture_mode_of(std::env::var(switch().0).ok().as_deref())
}

/// 🌍️ The languages of a message from `SEMIO_LANGUAGE`: the chosen one, else both (no default language).
#[must_use]
pub fn fixture_languages() -> Vec<&'static str> {
    match std::env::var("SEMIO_LANGUAGE").as_deref() {
        Ok("de") => vec!["de"],
        Ok("en") => vec!["en"],
        _ => vec!["en", "de"],
    }
}

fn lines_of(text: &str) -> usize {
    if text.is_empty() { 0 } else { text.split('\n').count() - usize::from(text.ends_with('\n')) }
}

fn short_sha(bytes: &[u8]) -> String {
    semio_framework_hash::sha256_hex(bytes)[..12].to_owned()
}

fn cut(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit { text.to_owned() } else { text.chars().take(limit).collect::<String>() + "…" }
}

/// 🔺️ The summary of a fixture a normal run refuses: sizes, line counts, short hashes and the first differing line (`expected` `None`: the fixture is missing).
#[must_use]
pub fn fixture_mismatch(path: &str, expected: Option<&[u8]>, actual: &[u8]) -> FixtureMismatch {
    let limit = switch().2;
    let after = String::from_utf8_lossy(actual);
    let Some(expected) = expected else {
        return FixtureMismatch { path: path.to_owned(), kind: "missing", expected_bytes: None, actual_bytes: actual.len(), expected_lines: None, actual_lines: lines_of(&after), expected_sha256: None, actual_sha256: short_sha(actual), line: None, expected_line: None, actual_line: None };
    };
    let before = String::from_utf8_lossy(expected);
    let (left, right): (Vec<&str>, Vec<&str>) = (before.split('\n').collect(), after.split('\n').collect());
    let first = (0..left.len().max(right.len())).find(|&index| left.get(index) != right.get(index));
    FixtureMismatch {
        path: path.to_owned(),
        kind: "changed",
        expected_bytes: Some(expected.len()),
        actual_bytes: actual.len(),
        expected_lines: Some(lines_of(&before)),
        actual_lines: lines_of(&after),
        expected_sha256: Some(short_sha(expected)),
        actual_sha256: short_sha(actual),
        line: first.map(|index| index + 1),
        expected_line: first.and_then(|index| left.get(index).map(|line| cut(line, limit))),
        actual_line: first.and_then(|index| right.get(index).map(|line| cut(line, limit))),
    }
}

fn render(template: &str, values: &[(&str, String)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let tail = &rest[open + 1..];
        match tail.find('}').and_then(|close| values.iter().find(|(name, _)| *name == &tail[..close]).map(|(_, value)| (close, value))) {
            Some((close, value)) => {
                out.push_str(value);
                rest = &tail[close + 1..];
            }
            None => {
                out.push('{');
                rest = tail;
            }
        }
    }
    out.push_str(rest);
    out
}

/// 🗣️ The mismatch as a sentence in each requested language, joined by ` / `.
#[must_use]
pub fn fixture_mismatch_text(mismatch: &FixtureMismatch, languages: &[&str]) -> String {
    let texts: serde_json::Value = serde_json::from_str(TEXTS).expect("the fixture update texts are JSON");
    let (environment, enabled, _) = switch();
    languages
        .iter()
        .map(|language| {
            let none = texts["messages"]["absent"][language].as_str().expect("absent text").to_owned();
            let number = |value: Option<usize>| value.map_or_else(|| none.clone(), |value| value.to_string());
            let quoted = |value: &Option<String>| value.as_ref().map_or_else(|| none.clone(), |value| serde_json::to_string(value).expect("a string encodes"));
            let mut values = vec![("path", mismatch.path.clone()), ("actualBytes", mismatch.actual_bytes.to_string()), ("actualLines", mismatch.actual_lines.to_string()), ("actualSha256", mismatch.actual_sha256.clone()), ("switch", environment.clone()), ("enabled", enabled.clone())];
            if mismatch.kind == "changed" {
                values.extend([("expectedBytes", number(mismatch.expected_bytes)), ("expectedLines", number(mismatch.expected_lines)), ("expectedSha256", mismatch.expected_sha256.clone().unwrap_or_else(|| none.clone())), ("line", number(mismatch.line)), ("expectedLine", quoted(&mismatch.expected_line)), ("actualLine", quoted(&mismatch.actual_line))]);
            }
            render(texts["messages"][format!("mismatch.{}", mismatch.kind)][language].as_str().expect("mismatch text"), &values)
        })
        .collect::<Vec<_>>()
        .join(" / ")
}

/// 🚫️ Why a fixture check did not pass: the diff of a normal run, or the write error of the update mode.
#[derive(Debug)]
pub enum FixtureError {
    /// A normal run met a fixture that would change.
    Mismatch(FixtureMismatch),
    /// The update mode could not write the fixture.
    Io(std::io::Error),
}

/// 🧫️ Holds `actual` against the fixture at `path` in the given mode: equal bytes pass; in `Normal` anything else is the mismatch and nothing is written; in `Update` a differing or missing fixture is written atomically (a hidden file beside it, then a rename).
///
/// # Errors
/// The mismatch of a normal run, or the I/O error of an update.
pub fn check_fixture(path: &Path, actual: &[u8], mode: FixtureMode) -> Result<FixtureOutcome, FixtureError> {
    let before = std::fs::read(path).ok();
    if before.as_deref() == Some(actual) {
        return Ok(FixtureOutcome::Same);
    }
    if mode == FixtureMode::Normal {
        return Err(FixtureError::Mismatch(fixture_mismatch(&path.display().to_string(), before.as_deref(), actual)));
    }
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let staged = parent.join(format!(".{}.fixture-update", std::process::id()));
    std::fs::create_dir_all(parent).and_then(|()| std::fs::write(&staged, actual)).and_then(|()| std::fs::rename(&staged, path)).map_err(|error| {
        let _ = std::fs::remove_file(&staged);
        FixtureError::Io(error)
    })?;
    Ok(FixtureOutcome::Written)
}

/// 🧫️ Holds a test output against its committed fixture in the mode of this process; a normal run that would change the fixture panics with the diff and writes nothing.
///
/// # Panics
/// On a mismatch in a normal run, or when the update mode cannot write the fixture.
#[track_caller]
pub fn expect_fixture(path: impl AsRef<Path>, actual: impl AsRef<[u8]>) -> FixtureOutcome {
    let path = path.as_ref();
    match check_fixture(path, actual.as_ref(), fixture_mode()) {
        Ok(outcome) => outcome,
        Err(FixtureError::Mismatch(mismatch)) => panic!("{}", fixture_mismatch_text(&mismatch, &fixture_languages())),
        Err(FixtureError::Io(error)) => panic!("fixture {}: {error}", path.display()),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
