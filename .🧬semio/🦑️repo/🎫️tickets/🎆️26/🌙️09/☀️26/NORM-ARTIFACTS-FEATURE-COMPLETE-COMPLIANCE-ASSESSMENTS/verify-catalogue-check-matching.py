"""🎯 Compare production trace matching with independent SQLite evaluation."""

import csv
import os
from pathlib import Path
import re
import sqlite3
import subprocess


ticket = Path(__file__).resolve().parent
workspace = next(parent.parent for parent in ticket.parents if parent.name == ".🧬semio")
source = workspace / "✏️s/🔌️plugins/📕️norm/⚖️compliance/🧭️spec-trace/🦀️.rs"
fixture = workspace / "✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/🧪️tests/🔬️unit/🧫️fixtures/catalogue-live-checks.tsv"
match = re.search(r"    pub fn matches_check_id\([\s\S]+?\n    }", source.read_text(encoding="utf-8"))
assert match
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
runner = generated / "catalogue-check-matching.rs"
binary = runner.with_suffix(".exe")
runner.write_text(
    "enum Realisation<'a> { Check(&'a [&'a str]) }\nimpl Realisation<'_> {\n"
    + match.group()
    + r"""
}

use std::io::{self, BufRead};

fn main() {
    let ids = ["en1997.7.6.2.bearing.B", "project.en1997.7.6.2.sliding.A", "project.hyd.A", "unrelated.other"];
    for fragments in io::stdin().lock().lines() {
        let fragments = fragments.unwrap();
        let fragments: Vec<_> = fragments.split(',').collect();
        let trace = Realisation::Check(&fragments);
        println!("{}", ids.iter().copied().filter(|id| trace.matches_check_id(id)).collect::<Vec<_>>().join(","));
    }
}
""",
    encoding="utf-8",
)
with fixture.open(encoding="utf-8", newline="") as stream:
    cases = list(csv.DictReader(stream, delimiter="\t"))
rustc = os.getenv("NORM_WITNESS_RUSTC")
command = [rustc] if rustc else ["repo", "tools", "exec", "--light", "rustup", "--", "run", "stable", "rustc"]
try:
    subprocess.run([*command, "--edition", "2024", str(runner), "-o", str(binary)], check=True, cwd=workspace)
    observed = subprocess.check_output([binary], text=True, input="\n".join(case["fragments"] for case in cases) + "\n").splitlines()
    assert len(observed) == len(cases)
    with sqlite3.connect(":memory:") as database:
        database.execute("CREATE TABLE result(id TEXT NOT NULL)")
        database.execute("CREATE TABLE fragment(text TEXT NOT NULL)")
        database.executemany("INSERT INTO result VALUES(?)", [
            ("en1997.7.6.2.bearing.B",), ("project.en1997.7.6.2.sliding.A",), ("project.hyd.A",), ("unrelated.other",),
        ])
        for case, rust_result in zip(cases, observed):
            database.execute("DELETE FROM fragment")
            database.executemany("INSERT INTO fragment VALUES(?)", [(part,) for part in case["fragments"].split(",")])
            reference = database.execute("""
                SELECT id FROM result WHERE EXISTS (
                    SELECT 1 FROM fragment WHERE text <> '' AND instr(id, text) > 0
                ) ORDER BY result.rowid
            """).fetchall()
            assert (rust_result or "-") == (",".join(row[0] for row in reference) or "-") == case["expected_result_ids"], case
finally:
    runner.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)
print(f"Production trace matching agreed with SQLite for all {len(cases)} cases.")
