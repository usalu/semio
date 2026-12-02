import csv
import io
import json
import os
import subprocess
from pathlib import Path


ticket = Path(__file__).resolve().parent
workspace = next(parent for parent in ticket.parents if (parent / "✏️s").is_dir())
clipboard = workspace / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard"
fixture = json.loads((clipboard / "🧪️tests/🧫️fixtures/🔣️.json").read_text(encoding="utf-8"))
generated = ticket / "🗑️generated" / "clipboard-tsv"
generated.mkdir(parents=True, exist_ok=True)
source = (clipboard / "🦀️.rs").read_text(encoding="utf-8")
start = source.index("pub fn tab_separated")
end = source.index("/// 📋️ Copies the bounding rectangle", start)


def rust_string(value):
    return json.dumps(value, ensure_ascii=False)


checks = []
for case in fixture["tabSeparated"]:
    rows = case["rows"]
    assert list(csv.reader(io.StringIO(case["text"], newline=""), delimiter="\t")) == rows, case
    expected = io.StringIO(newline="")
    csv.writer(expected, delimiter="\t", lineterminator="\n").writerows(rows)
    encoded = expected.getvalue().removesuffix("\n")
    vector = ", ".join("vec![" + ", ".join(f"{rust_string(field)}.to_string()" for field in row) + "]" for row in rows)
    checks.append(f"let rows = vec![{vector}];")
    checks.append(f"assert_eq!(tab_separated(&rows), {rust_string(encoded)}, {rust_string(case['id'])});")
    checks.append(f"assert_eq!(parse_tab_separated({rust_string(case['text'])}).unwrap(), rows);")

harness = generated / "clipboard.rs"
executable = generated / ("clipboard.exe" if os.name == "nt" else "clipboard")
harness.write_text(
    "type ClipboardError = String;\nfn invalid(message: &str) -> ClipboardError { message.to_string() }\n"
    + source[start:end]
    + "\nfn main() {\n"
    + "\n".join(checks)
    + "\n}\n",
    encoding="utf-8",
)
subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", str(harness), "-o", str(executable)], cwd=workspace, check=True)
subprocess.run([str(executable)], check=True)
print(f"{len(fixture['tabSeparated'])} clipboard cases matched the CSV oracle")
