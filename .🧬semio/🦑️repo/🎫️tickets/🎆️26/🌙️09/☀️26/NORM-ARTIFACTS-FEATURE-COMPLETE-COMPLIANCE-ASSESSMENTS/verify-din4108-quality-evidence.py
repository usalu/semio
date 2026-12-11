"""✅️ Compare DIN 4108 Annex B documentary checks to SQLite."""

import csv
from pathlib import Path
import re
import sqlite3
import subprocess
import sys

ticket = Path(__file__).resolve().parent
workspace = next(parent.parent for parent in ticket.parents if parent.name == ".🧬semio")
artifact = next(workspace.glob("✏️s/🔌️plugins/📕️norm/*/🧱️din4108/🏅*/🔖*/🪆*/✳*"))
module = artifact / "🧬️schema/💡️inferences/⚖️checks/🌬️part-7/📋️concept"
fixture = module / "🧪️tests/📋️quality-evidence.tsv"
rule = re.search(
    r"fn verified_at_accessible_stage\([^\n]*\{\n[^}]+\}", (module / "✅️quality/🦀️.rs").read_text(),
).group(0)
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
source = generated / "din4108-quality.rs"
binary = source.with_suffix(".exe")
source.write_text(rule + r'''
use std::io::{self, BufRead};

fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let fields: Vec<_> = line.split('\t').collect();
        let visual = verified_at_accessible_stage(fields[0], fields[1]);
        let measurement = verified_at_accessible_stage(fields[2], fields[3]);
        println!("{}\t{}", u8::from(visual), u8::from(measurement));
    }
}
''', encoding="utf-8")
compiler = sys.argv[1:] or ["repo", "tools", "exec", "--light", "rustc", "--"]
subprocess.run(compiler + ["--edition", "2024", str(source), "-o", str(binary)], check=True, cwd=workspace)

with fixture.open(newline="", encoding="utf-8") as file:
    cases = list(csv.reader(file, delimiter="\t"))[1:]
input_text = "".join("\t".join(row[1:5]) + "\n" for row in cases)
actual = subprocess.check_output([binary], text=True, input=input_text).splitlines()
with sqlite3.connect(":memory:") as db:
    for row, production in zip(cases, actual, strict=True):
        expected = db.execute("""
            WITH evidence(visual_time, visual_ref, measurement_time, measurement_ref) AS (VALUES (?, ?, ?, ?))
            SELECT visual_time='accessible' AND length(trim(visual_ref))>0,
                   measurement_time='accessible' AND length(trim(measurement_ref))>0 FROM evidence
        """, row[1:5]).fetchone()
        assert tuple(map(int, production.split("\t"))) == expected == tuple(status == "Info" for status in row[5:]), row[0]
print(f"DIN 4108 Annex B production decision matched SQLite for {len(cases)} evidence pairs.")
