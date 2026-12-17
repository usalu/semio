"""🧪 Compare the staged shared formula grammar to its pinned predecessor."""
from pathlib import Path
import hashlib
import json
import re
import subprocess
import sys

ticket = Path(__file__).parent
stage = ticket / "🗑️generated" / "formula-shared"
replay = ticket / "🗑️generated" / "formula-replay"
generated = ticket / "🗑️generated" / "formula-shared-law"
generated.mkdir(parents=True, exist_ok=True)
metadata = json.loads((stage / "inputs.json").read_text())
root = Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b")
assert hashlib.sha256((root / metadata["source"]).read_bytes()).hexdigest() == metadata["base"]
assert hashlib.sha256((stage / "root.rs").read_bytes()).hexdigest() == metadata["result"]
for name, item in metadata["parts"].items():
    assert hashlib.sha256((replay / (name + ".rs")).read_bytes()).hexdigest() == item["input"]
    assert hashlib.sha256((stage / (name + ".rs")).read_bytes()).hexdigest() == item["output"]
baseline = (replay / "baseline.rs").resolve()
if len(sys.argv) > 1 and sys.argv[1] in ("fused", "batch", "batch-token"):
    stage = ticket / "🗑️generated" / ("formula-shared-" + sys.argv[1])
elif len(sys.argv) > 1:
    optimized = ticket / "🗑️generated" / "formula-shared-opt"
    for name in ("root", "lexical", "reference", "semantic", "scalars"):
        candidate_text = (optimized / (name + ".rs")).read_text()
        assert candidate_text.replace("    #[inline(always)]\n", "").replace("#[inline(always)]\n", "") == (stage / (name + ".rs")).read_text()
    stage = optimized
candidate = (stage / "root.rs").resolve()
harness = generated / "law.rs"
source = r"""
extern crate self as semio_s_artifact_stdio_xlsx_base_vocabulary;
pub const XLSX_MAX_ROW: u32 = 1_048_576;
pub const XLSX_MAX_COLUMN: u32 = 16_383;
pub fn column_index(letters: &str) -> Option<u32> {
    if letters.is_empty() || !letters.chars().all(|c| c.is_ascii_alphabetic()) { return None; }
    let mut idx = 0u32;
    for c in letters.chars() { idx = idx.checked_mul(26)?.checked_add(c.to_ascii_uppercase() as u32 - 'A' as u32 + 1)?; }
    Some(idx - 1)
}
pub fn column_letter(mut index: u32) -> String {
    let mut letters = [0u8; 7]; let mut next = letters.len();
    loop { next -= 1; letters[next] = b'A' + (index % 26) as u8; if index < 26 { break; } index = index / 26 - 1; }
    std::str::from_utf8(&letters[next..]).unwrap().to_owned()
}
#[path = "__BASELINE__"] mod baseline;
#[path = "__CANDIDATE__"] mod candidate;
fn check(s: &str, row: i64, col: i64) {
    let expected = baseline::translate_formula(s, row, col);
    let mut cursor = candidate::FormulaScalars::default();
    let mut actual = String::new();
    for _ in 0..s.len().saturating_mul(100).saturating_add(128) {
        match cursor.advance(s, row, col).expect("candidate invalid") {
            candidate::ScalarStep::Progress => {},
            candidate::ScalarStep::Scalar(c) => actual.push(c),
            candidate::ScalarStep::Complete => {
                assert_eq!(actual, expected, "{s:?} row={row} col={col}");
                assert_eq!(candidate::translate_formula(s,row,col), expected);
                return;
            }
        }
    }
    panic!("candidate failed to complete: {s:?}");
}
#[test]
fn edge_and_independent_overlap() {
    let cases = ["", "A1+$B$1", "a1+$B$1", "$A1+A$1+$A$1", "A1:B2+1:5+A:C",
        "SUM(A1, A10)+named_A1", "\"A1\"\"B2\"&A1", "'O''Brien'!A1+Ünicode1",
        "[book.xlsx]Sheet1!A1+Table1[[#This Row],[A1]]", "foo.bar+A1_2",
        "A1+#REF!+$", "A1+\"unterminated", "[a['']b]+A1", "A1:[book]!", "1e3+A1",
        "XFE2+A1048577", "A999999999999999999999999999999", "$A:$B+1:1048576"];
    for s in cases { for (r,c) in [(0,0),(2,1),(-1,-1),(i64::MAX,i64::MIN)] { check(s,r,c); } }
    assert_eq!(candidate::translate_formula("A1+$B$1",2,1),"B3+$B$1");
    assert_eq!(candidate::translate_formula("$C$1+C1",2,0),"$C$1+C3");
}
#[test]
fn quoted_batch_boundaries() {
    for s in ["\"Ü🧬A1\"+A1", "\"a\"\"b\"+B2", "'O''Brien'!B2", "\"unterminated Ü🧬A1", "''!A1", "\"\"+A1"] {
        check(s, 1, 1);
    }
}
#[test]
fn randomized_source_parity() {
    let alphabet = ['A','a','Z','1','0','9','$',':','!','_','.','(',')','[',']','\'','"','+',' ', 'Ü', '🧬'];
    let mut seed = 0x7d1a_15e5_9a27_4d3bu64;
    for case in 0..30_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let len = (seed as usize % 36) + 1;
        let mut s = String::new();
        for _ in 0..len { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1); s.push(alphabet[(seed >> 32) as usize % alphabet.len()]); }
        let row = (case % 7) as i64 - 3; let col = (case % 11) as i64 - 5;
        check(&s,row,col);
    }
}
#[test]
fn unrelated_sheet_rewrite_api_remains_identical() {
    for s in ["A1+Sheet1!B2", "'Old Sheet'!$A$1", "Sheet1:Sheet3!A1", "[book]Sheet1!A1"] {
        assert_eq!(candidate::rewrite_sheet_references(s,"Sheet1",Some("Renamed"), &["Sheet1","Sheet2","Sheet3"]), baseline::rewrite_sheet_references(s,"Sheet1",Some("Renamed"), &["Sheet1","Sheet2","Sheet3"]));
        assert_eq!(candidate::rewrite_moved_sheet_references(s,"Sheet1",2,&["Sheet1","Sheet2","Sheet3"]), baseline::rewrite_moved_sheet_references(s,"Sheet1",2,&["Sheet1","Sheet2","Sheet3"]));
    }
}
"""
fixture_path = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🧪️tests/🧫️fixtures/🔣️.json"
fixture = json.loads(fixture_path.read_text())
def coordinates(cell):
    match = re.fullmatch(r"([A-Z]+)([0-9]+)", cell)
    column = 0
    for letter in match.group(1):
        column = column * 26 + ord(letter) - ord("A") + 1
    return int(match.group(2)), column
cases = []
for item in fixture["shift"]:
    fr, fc = coordinates(item["from"])
    tr, tc = coordinates(item["to"])
    cases.append((item, tr - fr, tc - fc))
for item in fixture["shiftOffGrid"]:
    cases.append((item, item["rows"], item["columns"]))
fixture_test = "\n#[test] fn authored_clipboard_formula_fixture() {\n"
for item, row, column in cases:
    formula, expected = (json.dumps(item[key], ensure_ascii=False) for key in ("formula", "expected"))
    fixture_test += f"check({formula}, {row}, {column}); assert_eq!(candidate::translate_formula({formula}, {row}, {column}), {expected});\n"
source += fixture_test + "}\n"
print("fixture sha256", hashlib.sha256(fixture_path.read_bytes()).hexdigest(), "cases", len(cases), flush=True)
harness.write_text(source.replace("__BASELINE__", str(baseline)).replace("__CANDIDATE__", str(candidate)))
print("base", metadata["base"], "candidate", hashlib.sha256(candidate.read_bytes()).hexdigest(), flush=True)
rustc = next((Path.home() / ".rustup/toolchains").glob("nightly-2026-07-20-*")) / "bin" / "rustc"
binary = generated / "law"
subprocess.run([str(rustc), "--edition=2021", "--test", str(harness), "-o", str(binary)], check=True)
subprocess.run(["repo", "tools", "exec", "--light", "python3", "--", "-c", "import subprocess,sys;sys.exit(subprocess.run([sys.argv[1]]).returncode)", str(binary)], check=True)
