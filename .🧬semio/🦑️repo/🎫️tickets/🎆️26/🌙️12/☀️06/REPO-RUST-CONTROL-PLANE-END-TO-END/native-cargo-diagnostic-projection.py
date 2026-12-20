from pathlib import Path
import json
import sqlite3
import subprocess
import sys
import tempfile

root, ticket = map(lambda value: Path(value).resolve(), sys.argv[1:])
fixture = json.loads((root / "🧪️tests/🧫️fixtures/diagnostic-projection.json").read_text())
module = root / "📣️diagnostics/🦀️.rs"
stdlib = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
source = [f"#[path = {json.dumps(str(module), ensure_ascii=False)}] mod projection;", "use projection::{DiagnosticLimits, DiagnosticProjection};", "fn main() {"]
db = sqlite3.connect(":memory:")
for case in fixture["cases"]:
    expected = case["expected"]
    rows = db.execute(
        """select value->>0,
                  case when value->>0 in ('error','error: internal compiler error') then 1 else 0 end,
                  case when value->>0 = 'warning' then 1 else 0 end,
                  length(cast(ifnull(nullif(value->>0,''),'unknown') as blob)) +
                  length(cast(ifnull(value->>1,'') as blob)) + length(cast(value->>2 as blob))
             from json_each(?)""",
        (json.dumps(case["input"]),),
    ).fetchall()
    admitted = []
    remaining = case["bytes"]
    for index, (_, _, _, length) in enumerate(rows):
        if len(admitted) < case["rows"] and length <= remaining:
            admitted.append(index)
            remaining -= length
    assert dict(kept=admitted, errors=sum(row[1] for row in rows), warnings=sum(row[2] for row in rows),
                truncated=len(admitted) != len(rows)) == expected, case
    source.extend(["{", "let mut p = DiagnosticProjection::default();",
                   f'let l=DiagnosticLimits {{ bytes:{case["bytes"]}, rows:{case["rows"]} }};'])
    def string(value):
        return json.dumps(value, ensure_ascii=False)
    for level, code, message in case["input"]:
        option = "None" if code is None else f"Some({string(code)})"
        source.append(f"p.observe({string(level)}, {option}, {string(message)}, l);")
    kept = ", ".join(string(case["input"][i][2]) for i in expected["kept"])
    source.append(f"assert_eq!(p.rows.iter().map(|r| r.message.as_str()).collect::<Vec<_>>(), [{kept}]);")
    source.append(f'assert_eq!((p.errors,p.warnings,p.truncated), ({expected["errors"]},{expected["warnings"]},{str(expected["truncated"]).lower()}));')
    source.append("}")
source.append("}")
for name in ("capture.json", "capture-policy.json"):
    def read(directory):
        return json.loads((directory / "🧬️schema" / name).read_text())
    assert read(root) == read(root.parent)
    limits = read(root)["definitions"]["ObservationLimits"]["const"]
    assert (limits["maximumDiagnosticRows"], limits["maximumDiagnosticBytes"]) == (64, 65536)
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="diagnostic-projection-", dir=generated) as temp:
    temp = Path(temp)
    rust = temp / "probe.rs"
    rust.write_text("\n".join(source) + "\n")
    output = temp / "probe"
    subprocess.run([stdlib, "--edition=2021", str(rust), "-o", str(output)], check=True)
    subprocess.run([output], check=True)
print(f"Rust production projection and independent SQLite oracle passed {len(fixture['cases'])} cases")
