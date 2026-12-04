"""🧪 Verify the live XLSX wire length against independent encoded extents."""
from pathlib import Path
import json
import shutil
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
editor = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔌️mounted-store/🦀️.rs").parents[2]
source = (editor / "🎮️commands/🦀️.rs").read_text()
rows = json.loads((editor / "🧪️tests/🧫️fixtures/📐️native-command-wire/🔣️.json").read_bytes())
command = source[source.index("pub enum XlsxEditorCommand"):source.index("\n#[path", source.index("pub enum XlsxEditorCommand"))]
helper = source[source.index("pub fn xlsx_native_edit_encoded_size"):source.index("//#region 🔖️OpBinaryCodec")]

oracle = sqlite3.connect(":memory:")
quoted = []
for row in rows:
    fields = {
        label: row.get(label, "") * row.get(label + "Repeats", 1)
        for label in ("sheet", "revision", "value", "range")
    }
    sizes = {label: oracle.execute("SELECT length(CAST(? AS BLOB))", (text,)).fetchone()[0]
             for label, text in fields.items()}
    def varint_width(value):
        return oracle.execute(
            "WITH RECURSIVE digits(n, width) AS (SELECT ?, 1 UNION ALL SELECT n / 128, width + 1 FROM digits WHERE n >= 128) SELECT max(width) FROM digits",
            (value,),
        ).fetchone()[0]
    kind = row["tool"]
    labels = {"set-cell": ("sheet", "revision", "value"),
              "set-array-formula": ("sheet", "revision", "value", "range"),
              "create-array-formula": ("sheet", "range", "value")}[kind]
    expected = 3 + sum(sizes[label] + varint_width(sizes[label]) for label in labels)
    if kind != "create-array-formula":
        expected += varint_width(row["row"]) + varint_width(row["column"])
    assert expected == row["bytes"], (kind, expected, row["bytes"])

    variant = {"set-cell": "SetCell", "set-array-formula": "SetArrayFormula",
               "create-array-formula": "CreateArrayFormula"}[kind]
    names = {"sheet": "sheet_name", "revision": "revision", "value": "value", "range": "range"}
    args = [f"{names[label]}: {json.dumps(fields[label], ensure_ascii=False)}.into()" for label in labels]
    if kind != "create-array-formula":
        args += [f"{label}: {row[label]}" for label in ("row", "column")]
    quoted.append(f"assert_size(XlsxEditorCommand::{variant} {{ {', '.join(args)} }}, {expected});")

preamble = """
extern crate self as semio_s_artifact_stdio_contract;
pub mod editing { pub enum SnapshotEditingCommand<C> { Native(C), Edit(()) } }
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
struct Allocator;
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static TEST_ALLOCATOR: Allocator = Allocator;
unsafe impl GlobalAlloc for Allocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}
fn assert_size(native: XlsxEditorCommand, expected: usize) {
    let command = editing::SnapshotEditingCommand::Native(native);
    let initial = ALLOCS.load(Ordering::Relaxed);
    let size = std::hint::black_box(xlsx_native_edit_encoded_size(std::hint::black_box(&command)));
    assert_eq!(ALLOCS.load(Ordering::Relaxed), initial);
    assert_eq!(size, Some(expected));
}
"""
with tempfile.TemporaryDirectory(prefix="native-wire-measure-", dir=ticket / "🗑️generated") as work:
    src = Path(work) / "law.rs"
    src.write_text(preamble + command + helper + "fn main(){\n" + "\n".join(quoted) + "\n}", encoding="utf-8")
    executable = Path(work) / ("law.exe" if sys.platform == "win32" else "law")
    subprocess.run([shutil.which("rustc"), "--edition=2021", str(src), "-o", str(executable)], check=True, timeout=30)
    subprocess.run([str(executable)], check=True, timeout=10)
print("Live allocation-free command measure matches independent SQLite extents for all three variants.")
