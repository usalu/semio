"""🧮️ Compare the native resolver with SQLite on the shared activation fixture."""
import json
from pathlib import Path
import re
import sqlite3
import subprocess

elements = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements")
fixture = elements / "🏛️ShellHost/🎯️input-ledger/🧪️tests/utility-activation.json"
source = elements / "🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔲️windows/🧰️window-actions-and-commands/🦀️.rs"
resolver = re.search(r"pub fn resolve_utility_activation[^}]+}", source.read_text()).group()
rows = json.loads(fixture.read_text())["cases"]
with sqlite3.connect(":memory:") as engine:
    expected = [engine.execute("""
        SELECT CASE
            WHEN :request = '' THEN NULL
            WHEN :select OR :prior IS NOT :request THEN :request
        END
    """, row).fetchone()[0] for row in rows]
assert expected == [row["next"] for row in rows]

def rust_option(value):
    return "None" if value is None else f"Some({json.dumps(value)})"

cases = "\n".join(
    f"assert_eq!(resolve_utility_activation({rust_option(row['prior'])}, "
    f"{json.dumps(row['request'])}, {str(row['select']).lower()}), {rust_option(next_value)});"
    for row, next_value in zip(rows, expected)
)
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
harness = generated / "utility-activation.rs"
harness.write_text(f"{resolver}\nfn main() {{ {cases} }}")
executable = generated / "utility-activation-check"
subprocess.run(["rustc", "--edition=2024", "-o", str(executable), str(harness)], check=True)
subprocess.run([str(executable)], check=True)
print(f"{len(rows)} native activation decisions matched SQLite")
