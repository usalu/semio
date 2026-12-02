"""🧭 Check the production InsertCell parent and created paths against neutral XML fixtures."""

import json
from pathlib import Path
import re
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
source = next(Path("✏️s").glob("**/📕️xlsx/**/🧭️canonical-edit/🦀️.rs")).read_text()
insertion = source[source.index("fn prepare_cell_insertion("):source.index("pub(super) fn remove_cell_plan(")]
paths = re.findall(r"let parent_depth = cell_path\.len\(\);\s+cell_path\.(?:push\(index\)|extend\(\[index, 0\]\));", insertion)
assert len(paths) == 2
parent_expression = re.search(r"diff_at_path\((&cell_path\[\.\.parent_depth\]), leaf\)", insertion)[1]
parent = f"let parent = {parent_expression};"
cases = json.loads((ticket / "xlsx-insert-cell-path-cases.json").read_text())["cases"]
checks = []
for case in cases:
    new_row = case["id"] == "new-row-interleaved-nodes"
    row = "None" if new_row else f"Some({case['parentPath'][-1]})"
    worksheet = case["parentPath"] if new_row else case["parentPath"][:-1]
    expected = f"(vec!{case['parentPath']}, vec!{case['createdPath']})"
    checks.append(f"assert_eq!(translated(vec!{worksheet}, {row}, {case['insertIndex']}), {expected});")

with tempfile.TemporaryDirectory(prefix="insertion-path-", dir=ticket / "🗑️generated") as temporary:
    directory = Path(temporary)
    program = directory / "main.rs"
    binary = directory / "insert-path-check"
    program.write_text(
        "fn translated(mut cell_path: Vec<usize>, row: Option<usize>, index: usize) -> (Vec<usize>, Vec<usize>) {\n"
        "let parent_depth = if let Some(row_index) = row {\ncell_path.push(row_index);\n"
        + paths[0]
        + "\nparent_depth\n} else {\n"
        + paths[1]
        + "\nparent_depth\n};\n"
        + parent
        + "\n(parent.to_vec(), cell_path)\n}\nfn main() {\n"
        + "\n".join(checks)
        + "\n}\n"
    )
    subprocess.run(["rustc", "--edition=2021", str(program), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print(f"{len(checks)} production insertion paths matched the neutral XML reference")
