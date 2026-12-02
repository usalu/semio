"""🧭 Check the production RemoveCell path translation against the neutral XML cases."""

import json
from pathlib import Path
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
source = next(Path("✏️s").glob("**/📕️xlsx/**/🧭️canonical-edit/🦀️.rs")).read_text()
remove = source[source.index("fn remove_cell_plan_inner("):source.index("pub(super) fn inserted_cell_coordinates(")]
start = remove.index("        if path.starts_with(parent)")
end = remove.index("        let dependent =", start)
translation = remove[start:end]
cases = json.loads((ticket / "xlsx-remove-cell-path-cases.json").read_text())["cases"]
checks = []
for case in cases:
    parent, index = case["removedPath"][:-1], case["removedPath"][-1]
    for path in case["paths"].values():
        checks.append(f"assert_eq!(translate(vec!{path['before']}, &{parent}, {index}), vec!{path['after']});")

with tempfile.TemporaryDirectory(prefix="remove-path-", dir=ticket / "🗑️generated") as temporary:
    directory = Path(temporary)
    program = directory / "main.rs"
    binary = directory / "remove-path-check"
    program.write_text(
        "fn translate(mut path: Vec<usize>, parent: &[usize], index: usize) -> Vec<usize> {\n"
        + translation
        + "    path\n}\nfn main() {\n"
        + "\n".join(checks)
        + "\n}\n",
    )
    subprocess.run(["rustc", "--edition=2021", str(program), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print(f"{len(checks)} production path translations matched the neutral XML reference")
