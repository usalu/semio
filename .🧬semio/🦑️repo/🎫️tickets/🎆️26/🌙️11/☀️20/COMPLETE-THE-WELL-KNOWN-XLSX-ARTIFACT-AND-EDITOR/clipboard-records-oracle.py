"""🧪 Verify XLSX clipboard record separators against Python's CSV library."""

import csv
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib


def rust_string(value):
    return json.dumps(value, ensure_ascii=False)


root = Path(__file__).resolve().parents[7]
artifact = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx"
clipboard = next(artifact.glob("**/📋️clipboard/🦀️.rs"))
fixture = json.loads((clipboard.parent / "🧪️tests/🧫️fixtures/🔣️.json").read_text(encoding="utf-8"))
cases = [*fixture["tabSeparated"], {"id": "paste", "text": fixture["paste"]["text"]}]
source = clipboard.read_text(encoding="utf-8")
parser = source[source.index("pub fn parse_tab_separated"):].split("\n}\n", 1)[0] + "\n}"
assertions = []
for case in cases:
    rows = list(csv.reader(io.StringIO(case["text"], newline=""), delimiter="\t", strict=True))
    assert case.get("rows", rows) == rows, case["id"]
    expected = ", ".join("vec![" + ", ".join(map(rust_string, row)) + "]" for row in rows)
    assertions.append(
        "assert_eq!(parse_tab_separated(" + rust_string(case["text"]) + ").unwrap(), "
        + "vec![" + expected + "], " + rust_string(case["id"]) + ");"
    )
malformed = fixture["malformedTabSeparated"]
for text in malformed:
    try:
        list(csv.reader(io.StringIO(text, newline=""), delimiter="\t", strict=True))
    except csv.Error:
        assertions.append("assert!(parse_tab_separated(" + rust_string(text) + ").is_err());")
    else:
        raise AssertionError(f"csv.reader unexpectedly accepted {text!r}")
limit = fixture["tabSeparatedCapacity"]
record = limit["record"]
allowed = limit["allowedRecords"]
assert len(list(csv.reader(io.StringIO(record * allowed, newline=""), delimiter="\t", strict=True))) == allowed
assertions += [
    f"let record = {rust_string(record)};",
    f"assert_eq!(parse_tab_separated(&record.repeat({allowed})).unwrap().len(), {allowed});",
    f"assert!(parse_tab_separated(&record.repeat({allowed + 1})).is_err());",
]
capacity = next(line for line in source.splitlines() if line.startswith("pub const MAX_CELLS:"))
program = (
    "type ClipboardError = String; fn invalid(message: &str) -> String { message.into() }\n"
    + capacity + "\n"
    + parser + "\nfn main() {\n" + "\n".join(assertions) + "\n}\n"
)
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
channel = tomllib.loads((root / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
compiler = sys.argv[1:] or ["repo", "tools", "exec", "--light", "rustup", "--", "run", channel, "rustc"]
with tempfile.TemporaryDirectory(prefix="tsv-", dir=generated) as work:
    binary = Path(work) / ("check.exe" if sys.platform == "win32" else "check")
    subprocess.run([*compiler, "-o", str(binary), "-"], input=program.encode(), check=True)
    subprocess.run([str(binary)], check=True)
print(f"{len(cases)} TSV fixtures match csv.reader and the paste capacity is enforced")
print(f"{len(malformed)} malformed TSV fixtures are refused by both parsers")
