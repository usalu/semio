"""📗 Exercise the production cache-write boundary and verify the workbook with LibreOffice."""

import json
import pathlib
import subprocess
import sys
import tempfile

import openpyxl

ticket = pathlib.Path(__file__).parent
mutations = pathlib.Path(sys.argv[1]) / "🧬️schema/🧬️mutations"
fixture = json.loads((mutations / "🧪️tests/🔬️unit/worksheet-cache-preview.json").read_text())
source = (mutations / "🧮️recalculation/🦀️.rs").read_text()
start = source.index("struct SheetCacheEdits")
helper = source[start:source.index("fn recalculated_from", start)]
sequence_start = source.index("fn apply_sequence")
sequence_end = source.index("\n}", sequence_start) + 2
helper += source[sequence_start:sequence_end] + "\n"
assert "recalculated_from(base, &mut next, Some(capture))" in source
assert "append_recalculated_caches(snapshot, Cow::Owned(next), mutations)" in source

support = r"""
use std::{borrow::Cow, sync::atomic::{AtomicUsize, Ordering}};
extern crate self as semio_os_kernel;

static COPIES: AtomicUsize = AtomicUsize::new(0);
static VALIDATIONS: AtomicUsize = AtomicUsize::new(0);
static DIFF_CALLS: AtomicUsize = AtomicUsize::new(0);

struct XlsxSnapshot { cells: Vec<u32>, valid: bool }
impl Clone for XlsxSnapshot {
    fn clone(&self) -> Self {
        COPIES.fetch_add(self.cells.len(), Ordering::Relaxed);
        Self { cells: self.cells.clone(), valid: self.valid }
    }
}
impl XlsxSnapshot {
    fn validate_authority(&self) -> Result<(), ()> {
        VALIDATIONS.fetch_add(1, Ordering::Relaxed);
        self.valid.then_some(()).ok_or(())
    }
}
#[derive(Default, PartialEq, Eq)]
struct XlsxDiff(Option<u32>);
enum XlsxMutation { Unchanged, Change(u32), Refuse }
struct Outcome(Option<XlsxDiff>);
struct Admitted(XlsxDiff);
impl Admitted {
    fn diff(&self) -> &XlsxDiff { &self.0 }
    fn into_parts(self) -> (XlsxDiff, Vec<()>) { (self.0, Vec::new()) }
}
impl Outcome {
    fn admit(self) -> protocol::MutationAdmission {
        match self.0 {
            Some(diff) => protocol::MutationAdmission::Admitted(Admitted(diff)),
            None => protocol::MutationAdmission::Refused,
        }
    }
}
pub trait ColdMutation {
    fn diff(&self, snapshot: &XlsxSnapshot) -> Outcome;
    fn inverse(&self, snapshot: &XlsxSnapshot) -> Result<Vec<Self>, ()> where Self: Sized;
}
impl ColdMutation for XlsxMutation {
    fn diff(&self, _: &XlsxSnapshot) -> Outcome {
        DIFF_CALLS.fetch_add(1, Ordering::Relaxed);
        match self {
            Self::Unchanged => Outcome(Some(XlsxDiff::default())),
            Self::Refuse => Outcome(None),
            Self::Change(value) => Outcome(Some(XlsxDiff(Some(*value)))),
        }
    }
    fn inverse(&self, snapshot: &XlsxSnapshot) -> Result<Vec<Self>, ()> {
        match self {
            Self::Change(99) => Err(()),
            Self::Change(_) => Ok(vec![Self::Change(snapshot.cells[0])]),
            _ => Ok(Vec::new()),
        }
    }
}
fn apply_to(snapshot: &XlsxSnapshot, mutation: &XlsxMutation) -> Option<XlsxSnapshot> {
    let mut next = snapshot.clone();
    apply_checked(&mut next, mutation)?;
    Some(next)
}
fn apply_checked(next: &mut XlsxSnapshot, mutation: &XlsxMutation) -> Option<()> {
    let protocol::MutationAdmission::Admitted(outcome) = ColdMutation::diff(mutation, next).admit() else { return None };
    protocol::apply_diff_cold_into(outcome.diff(), next).ok()
}
mod protocol {
    use super::*;
    pub use super::ColdMutation;
    pub trait ColdMutationDiff { fn absorb(&mut self, next: Self); }
    impl ColdMutationDiff for XlsxDiff {
        fn absorb(&mut self, next: Self) { if next.0.is_some() { self.0 = next.0; } }
    }
    pub enum MutationAdmission { Admitted(Admitted), Refused }
    pub fn apply_diff_cold_into(diff: &XlsxDiff, snapshot: &mut XlsxSnapshot) -> Result<(), ()> {
        snapshot.validate_authority()?;
        if let Some(value) = diff.0 { snapshot.cells[0] = value; }
        Ok(())
    }
}
"""
verification = r"""
fn main() {
    let source = XlsxSnapshot { cells: vec![32; 4096], valid: true };
    assert!(matches!(apply_sequence(&source, &[]), Some(Cow::Borrowed(_))));
    assert_eq!(COPIES.load(Ordering::Relaxed), 0);
    let mut next = Cow::Borrowed(&source);
    assert_eq!(apply_recalculation(&mut next, &XlsxMutation::Unchanged, None, true).ok(), Some(false));
    assert_eq!(VALIDATIONS.load(Ordering::Relaxed), 1);
    assert!(matches!(apply_recalculation(&mut next, &XlsxMutation::Refuse, None, true), Err(CacheEditError::Apply)));
    assert_eq!(COPIES.load(Ordering::Relaxed), 0);
    assert!(matches!(next, Cow::Borrowed(_)));
    assert_eq!(apply_recalculation(&mut next, &XlsxMutation::Change(34), None, true).ok(), Some(true));
    assert_eq!(COPIES.load(Ordering::Relaxed), 4096);
    assert_eq!(next.cells[0], 34);
    assert_eq!(source.cells[0], 32);
    assert_eq!(apply_recalculation(&mut next, &XlsxMutation::Change(36), None, true).ok(), Some(true));
    assert_eq!(COPIES.load(Ordering::Relaxed), 4096);
    assert_eq!(next.cells[0], 36);

    let invalid = XlsxSnapshot { cells: vec![], valid: false };
    let mut next = Cow::Borrowed(&invalid);
    assert!(matches!(apply_recalculation(&mut next, &XlsxMutation::Unchanged, None, true), Err(CacheEditError::Apply)));
    assert!(matches!(next, Cow::Borrowed(_)));

    let mut next = Cow::Owned(XlsxSnapshot { cells: vec![32; 4096], valid: true });
    let mut combined = XlsxDiff::default();
    let mut inverse_groups = Vec::new();
    let mut capture = SheetCacheEdits { combined: &mut combined, inverse_groups: &mut inverse_groups };
    let before = DIFF_CALLS.load(Ordering::Relaxed);
    assert_eq!(apply_recalculation(&mut next, &XlsxMutation::Change(34), Some(&mut capture), true).ok(), Some(true));
    assert_eq!(apply_recalculation(&mut next, &XlsxMutation::Change(36), Some(&mut capture), true).ok(), Some(true));
    assert_eq!(DIFF_CALLS.load(Ordering::Relaxed) - before, 2);
    assert_eq!(COPIES.load(Ordering::Relaxed), 4096);
    assert!(matches!(apply_recalculation(&mut next, &XlsxMutation::Change(99), Some(&mut capture), true), Err(CacheEditError::Inverse)));
    assert_eq!(next.cells[0], 36);
    assert_eq!(capture.combined.0, Some(36));
    assert!(matches!(capture.inverse_groups.as_slice(), [first, second]
        if matches!(first.as_slice(), [XlsxMutation::Change(32)])
        && matches!(second.as_slice(), [XlsxMutation::Change(34)])));
}

"""
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
with tempfile.TemporaryDirectory(dir=generated, prefix="cache") as scratch:
    path = pathlib.Path(scratch) / "probe.rs"
    path.write_text(support + helper + verification)
    binary = path.parent / "probe"
    subprocess.run([rustc, "--edition=2021", "-A", "private_interfaces", str(path), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)

    input_dir = path.parent / "in"
    output = path.parent / "out"
    input_dir.mkdir()
    output.mkdir()
    profile = (path.parent / "profile").as_uri()
    base = fixture["base"]
    for index, case in enumerate(fixture["cases"]):
        workbook = openpyxl.Workbook()
        workbook.active.title = base["sheet"]
        workbook.active["A1"] = base["source"]
        results = workbook.create_sheet("Results")
        results["A1"] = "=" + base["formula"]
        if case["kind"] == "append":
            workbook.create_sheet(case["name"])
        elif case["kind"] == "rename":
            workbook[base["sheet"]].title = case["name"]
            results["A1"] = results["A1"].value.replace(base["sheet"] + "!", case["name"] + "!")
        elif case["kind"] == "remove":
            workbook.remove(workbook[base["sheet"]])
            results["A1"] = results["A1"].value.replace(base["sheet"] + "!A1", "#REF!")
        elif case["kind"] == "cell":
            workbook[base["sheet"]]["A1"] = case["source"]
        elif case["kind"] != "none":
            raise AssertionError(case)
        workbook.save(input_dir / f"{index}.xlsx")
    subprocess.run(["soffice", "--headless", f"-env:UserInstallation={profile}", "--convert-to", "xlsx:Calc MS Excel 2007 XML", "--outdir", str(output), *map(str, sorted(input_dir.glob("*.xlsx")))], check=True, capture_output=True)
    for index, case in enumerate(fixture["cases"]):
        workbook = openpyxl.load_workbook(output / f"{index}.xlsx", data_only=True)
        assert workbook.sheetnames == case["expectedSheets"], case
        value = workbook["Results"]["A1"].value
        assert value == case["expectedCache"], (case, value)
print(f"Actual cache boundary verified clone-on-write and authority; LibreOffice matched {len(fixture['cases'])} workbook cases")
