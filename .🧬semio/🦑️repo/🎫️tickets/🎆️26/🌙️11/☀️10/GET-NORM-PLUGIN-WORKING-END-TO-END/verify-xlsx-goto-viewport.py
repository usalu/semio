import json
from pathlib import Path
import sqlite3
import subprocess
import sys

base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor")
fixture = json.loads((base / "🔎️find/🧪️tests/🔬️unit/goto.json").read_text())["viewport"]
main = (base / "🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs").read_text()
start = main.index("const GRID_ROW_MARGIN")
end = main.index("\nfn cell_arguments", start)
for case in fixture:
    (used_row, used_column), (row, column) = case["used"], case["target"]
    with sqlite3.connect(":memory:") as oracle:
        dimensions = oracle.execute(
            "select min(1048576, max(?, ?) + 50), min(16384, max(?, ?) + 11)",
            (used_row, row, used_column, column),
        ).fetchone()
    assert dimensions == tuple(case["expected"])
harness = Path(sys.argv[1]) / "xlsx-goto-viewport.rs"
binary = harness.with_suffix("")
cases = [
    f'assert_eq!(grid_extent({tuple(case["used"])}, Some({tuple(case["target"])})), {tuple(case["expected"])});'
    for case in fixture
]
harness.write_text(
    "const XLSX_MAX_ROW: u32 = 1_048_576;\nconst XLSX_MAX_COLUMN: u32 = 16_383;\n"
    + main[start:end] + "\nfn main() {\n"
    + "\n".join(cases) + "\n}\n"
)
subprocess.run(["rustc", "--edition=2021", "--crate-name", "xlsx_goto_viewport", str(harness), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
print(f"{len(fixture)} worksheet viewport extents matched Rust grid and SQLite")
