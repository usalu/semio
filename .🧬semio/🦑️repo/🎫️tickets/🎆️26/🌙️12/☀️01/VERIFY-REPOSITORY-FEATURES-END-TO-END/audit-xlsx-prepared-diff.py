"""🧪 Exercise actual prepared diff handoff without compiling the XLSX dependency graph."""

import os
from pathlib import Path
import subprocess
import sys


SHIMS = r'''
#![allow(dead_code)]
use std::cell::Cell;
use std::sync::Arc;
type XlsxDiff = u32;

struct XmlPart { document: Document }
struct Document { root: Option<u32> }
struct XlsxSnapshot { xml_parts: Vec<XmlPart>, applies: Cell<u32>, allow_apply: Cell<bool> }
struct Worksheet { node_path: Vec<usize> }
struct ArrayCreation { worksheet: Worksheet }
struct Vacancy { complete: bool, storage: usize }

impl Vacancy {
    fn is_complete(&self) -> bool { self.complete }
    fn sheet_data_index(&self, _: &u32) -> Result<usize, String> { Ok(3) }
    fn insertion_placement(&self) -> Result<u32, String> { Ok(7) }
}

struct ArrayCreationPreview {
    snapshot: Arc<XlsxSnapshot>,
    creation: Option<ArrayCreation>,
    part_index: usize,
    vacancy: Vacancy,
    refused: bool,
}

mod cell_address {
    pub struct ResolvedXlsxWorksheetAddress<'a> { pub part_index: usize, pub node: &'a u32 }
    pub fn scoped_node_at_path<'a>(root: &'a u32, _: &[usize]) -> Result<(&'a u32, ()), String> { Ok((root, ())) }
}

enum ArrayCreationPlanMode { Forward }
struct Plan { diff: XlsxDiff }
fn finish_array_formula_plan(_: &XlsxSnapshot, _: &ArrayCreation, _: ArrayCreationPlanMode, resolved: cell_address::ResolvedXlsxWorksheetAddress<'_>, placement: Option<u32>) -> Result<Plan, String> {
    Ok(Plan { diff: resolved.node + placement.unwrap() })
}

mod protocol {
    use super::*;
    pub fn apply_diff_cold(diff: &XlsxDiff, source: &XlsxSnapshot) -> Result<XlsxSnapshot, &'static str> {
        source.applies.set(source.applies.get()+1);
        if !source.allow_apply.get() { return Err("unpublished apply refused"); }
        Ok(XlsxSnapshot { xml_parts: vec![XmlPart { document: Document { root: Some(*diff) } }], applies: Cell::new(0), allow_apply: Cell::new(true) })
    }
}
'''

CHECK = r'''
fn main() {
    let source = Arc::new(XlsxSnapshot { xml_parts: vec![XmlPart { document: Document { root: Some(31) } }], applies: Cell::new(0), allow_apply: Cell::new(false) });
    let mut preview = ArrayCreationPreview { snapshot: source.clone(), creation: Some(ArrayCreation { worksheet: Worksheet { node_path: vec![3] } }), part_index: 0, vacancy: Vacancy { complete: false, storage: 1 }, refused: false };
    assert_eq!(preview.prepared_diff().unwrap_err(), "array creation vacancy is incomplete");
    preview.vacancy.complete = true;
    assert_eq!(preview.prepared_diff().unwrap_err(), "retire array vacancy storage before applying the preview");
    preview.vacancy.storage = 0;
    assert_eq!(preview.prepared_diff().unwrap(), 38);
    assert_eq!(source.applies.get(), 0);
    assert_eq!(preview.finish().err().unwrap(), "unpublished apply refused");
    assert_eq!(preview.prepared_diff().unwrap(), 38);
    source.allow_apply.set(true);
    let (creation, result) = preview.finish().unwrap();
    assert_eq!(creation.worksheet.node_path, [3]);
    assert_eq!(source.applies.get(), 2);
    assert_eq!(source.xml_parts[0].document.root, Some(31));
    assert_eq!(result.xml_parts[0].document.root, Some(38));
    assert_eq!(preview.prepared_diff().unwrap_err(), "array creation vacancy is incomplete");
}
'''


def main():
    """🔬 Compile both actual methods and instrument the application boundary."""
    generated = Path(__file__).resolve().parent / "🗑️generated"
    source = Path(sys.argv[1]).read_text(encoding="utf-8")
    start = source.index("    pub fn prepared_diff")
    end = source.index("\n}\n\n/// 🚦️ Selects forward planning", start)
    body = source[start:end]
    harness = generated / "xlsx-prepared-diff.rs"
    binary = generated / ("xlsx-prepared-diff.exe" if os.name == "nt" else "xlsx-prepared-diff")
    harness.write_text(
        f"{SHIMS}\nimpl ArrayCreationPreview {{\n fn next_release_bytes(&self) -> usize {{ self.vacancy.storage }}\n{body}\n}}\n{CHECK}",
        encoding="utf-8",
    )
    subprocess.run(["rustc", "--edition=2021", str(harness), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
    print("Forward diff readiness, storage refusal, failed application retry and successful transfer passed")


if __name__ == "__main__":
    main()
