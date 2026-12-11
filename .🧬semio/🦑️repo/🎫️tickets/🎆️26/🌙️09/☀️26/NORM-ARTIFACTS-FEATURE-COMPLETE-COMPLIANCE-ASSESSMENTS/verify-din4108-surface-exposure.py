"""🍂 Cross-check the DIN/TS 4108-8 exposure criterion with Rust, JSON Schema and SQLite."""

import json
import os
from pathlib import Path
import re
import sqlite3
import subprocess

from jsonschema import Draft202012Validator

ticket = Path(__file__).resolve().parent
workspace = next(parent.parent for parent in ticket.parents if parent.name == ".🧬semio")
module = workspace / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🍂️part-8"
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
runner = generated / "din4108-surface-exposure.rs"
binary = runner.with_suffix(".exe")
source = (module / "🦀️.rs").read_text(encoding="utf-8")
function = re.search(r"^fn exposure\(.*?^\}", source, re.M | re.S)[0]
runner.write_text(function + r"""
use std::io::{self, BufRead};
fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let fields: Vec<_> = line.split('\t').collect();
        let hours = std::array::from_fn(|day| fields[3 + day].parse::<f64>().unwrap_or(f64::NAN));
        let result = exposure(fields[0], fields[1], fields[2] == "true", hours);
        println!("{}", match result {
            Some((_, true)) => "warning",
            Some((_, false)) => "info",
            None => "unverified",
        });
    }
}
""", encoding="utf-8")
rust = os.getenv("DIN_WITNESS_RUSTC")
tool = [rust] if rust else ["repo", "tools", "exec", "--light", "rustup", "--", "run", "stable", "rustc"]
subprocess.run([*tool, "--edition", "2024", str(runner), "-o", str(binary)], check=True, cwd=workspace)

schema = json.loads((module / "🔣️.json").read_text(encoding="utf-8"))
Draft202012Validator.check_schema(schema)
validator = Draft202012Validator(schema)
cases = json.loads((module / "🧪️tests/🔣️.json").read_text(encoding="utf-8"))
rows = [case["evidence"] for case in cases]
inputs = "".join("\t".join(map(str, [row["location"], row["reference"], str(row["completeConsecutiveDays"]).lower(), *row["hoursAbove80"]])) + "\n" for row in rows)
rust_results = subprocess.check_output([binary], text=True, input=inputs).splitlines()
assert len(rust_results) == len(cases)
with sqlite3.connect(":memory:") as sql:
    for case, row, rust_result in zip(cases, rows, rust_results):
        valid = validator.is_valid(row)
        oracle, valid_input = sql.execute("""
            WITH durations AS (SELECT value AS hours FROM json_each(?)),
            evidence AS (
              SELECT trim(?) <> '' AND trim(?) <> '' AND COUNT(*) = 5
                AND SUM(typeof(hours) IN ('integer', 'real') AND hours BETWEEN 0 AND 24) = 5 AS valid,
                MIN(hours) AS shortest
              FROM durations
            )
            SELECT CASE WHEN NOT valid OR ? <> 1 THEN 'unverified'
              WHEN shortest >= 12 THEN 'warning'
              ELSE 'info' END, valid
            FROM evidence
        """, (json.dumps(row["hoursAbove80"]), row["location"], row["reference"], row["completeConsecutiveDays"])).fetchone()
        assert oracle == rust_result == case["expected"], case["id"]
        assert valid == bool(valid_input), case["id"]
print(f"Rust, JSON Schema and SQLite agreed on {len(cases)} surface-exposure cases.")
