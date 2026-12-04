"""🧪️ Check the actual Rust recipient predicate against neutral cases and SQLite."""

import json
from pathlib import Path
import re
import sqlite3
import subprocess
import sys

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
OUTPUT = TICKET / "🗑️generated"
SOURCE = next(ROOT.glob("🧰*/🛍*/💻*/🔨*/🔌*/🧵*/🧾*/📥*/📬*/👶*/🦀️.rs"))

rows = json.loads((TICKET / "flow-mutation-recipient.json").read_text(encoding="utf-8"))
sizes = {"unit": 0, "flow": 0, "u64": 8}
expected = []
with sqlite3.connect(":memory:") as oracle:
    for row in rows:
        nominal = row["reserve"]
        answer, = oracle.execute(
            "select ? > 0 or ? or ? * ? > 0",
            (row["items"], row["pages"], sizes[row["kind"]], nominal),
        ).fetchone()
        assert bool(answer) == row["occupied"], row
        expected.append(str(bool(answer)).lower())

source = SOURCE.read_text(encoding="utf-8")
predicate = re.search(r"^fn mutation_recipient_is_occupied<T>[^\n]+", source, re.MULTILINE)
if predicate is None:
    old = "emit.has_artifact_mutations()||emit.artifact_mutation_pages.is_some()||emit.artifact_mutations.capacity()!=0"
    assert old in source
    rust_predicate = """fn mutation_recipient_is_occupied<T>(mutations:&Vec<T>,pages:bool)->bool {
        !mutations.is_empty() || pages || mutations.capacity()!=0
    }"""
else:
    rust_predicate = predicate[0]
rust = ["use std::mem::size_of;", "enum FlowMutation {}", rust_predicate, "fn main() {"]
for row in rows:
    element = {"unit": "()", "flow": "FlowMutation", "u64": "u64"}[row["kind"]]
    binding = "let mut" if row["items"] else "let"
    rust.append(f"{binding} items = Vec::<{element}>::with_capacity({row['reserve']});")
    if row["items"]:
        value = {"unit": "()", "u64": "17"}[row["kind"]]
        rust.append(f"for _ in 0..{row['items']} {{ items.push({value}); }}")
    rust.append(f'println!("{{}}", mutation_recipient_is_occupied(&items,{str(row["pages"]).lower()}));')
rust.append("}")
staged = OUTPUT / "flow-mutation-recipient.rs"
staged.write_text("\n".join(rust) + "\n", encoding="utf-8")
binary = OUTPUT / ("flow-mutation-recipient.exe" if sys.platform == "win32" else "flow-mutation-recipient")
compiler = subprocess.check_output(["repo", "tools", "exec", "--light", "rustup", "--", "which", "rustc"],
                                   cwd=ROOT, text=True).strip()
subprocess.run([compiler, "--crate-name", "flow_mutation_recipient", str(staged), "-o", str(binary)],
               cwd=ROOT, check=True)
result = subprocess.run([str(binary)], cwd=ROOT, text=True, capture_output=True, check=True)
actual = result.stdout.splitlines()
assert len(actual) == len(expected), actual
mismatches = [(row["name"], want, got) for row, want, got in zip(rows, expected, actual) if want != got]
assert not mismatches, mismatches
print(f"{len(rows)} actual Rust recipient decisions agree with the neutral fixture and SQLite.")
