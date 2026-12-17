import csv
import io
import json
from pathlib import Path
import shutil
import subprocess

root = Path(__file__).parent
out = root / "🗑️generated" / "native-paste-text-work"
fixture = json.loads((root / "native-paste-text-grammar-cases.json").read_text())
grammar = (out / "text.rs").read_text().split('#[path = "text/funded-rows.rs"]', 1)[0].split("\n", 1)[1]
grammar = grammar.replace("use semio_framework_kernel::CLIPBOARD_TEXT_MAX_BYTES;", "")
grammar = grammar.replace(", semio_framework_value::RetireOwned", "").replace("#[derive(semio_framework_value::RetireOwned)]\n", "")
harness = (root / "native-paste-text-grammar-fixture.inc").read_text()
literal = lambda value: json.dumps(value, ensure_ascii=False)
cases = []
for raw in fixture["valid"]:
    rows = list(csv.reader(io.StringIO(raw, newline=""), delimiter="\t", strict=True))
    expected = "[" + ",".join("&[" + ",".join(map(literal, row)) + "][..]" for row in rows) + "]"
    cases.append(f"    assert_rows({literal(raw)}, &{expected});")
source = out / "grammar-fixture.rs"
source.write_text(grammar + "\n" + harness.replace("    DECLARED_CASES", "\n".join(cases)))
rustc = shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc")
binary = out / "grammar-fixture"
subprocess.run([rustc, "--edition=2024", "--test", str(source), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
