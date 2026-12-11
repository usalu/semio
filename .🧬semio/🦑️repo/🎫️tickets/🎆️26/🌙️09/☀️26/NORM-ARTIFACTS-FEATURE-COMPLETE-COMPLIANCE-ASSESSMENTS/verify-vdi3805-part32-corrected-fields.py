"""🚿 Compare the Part 5, 24 and 32 correction rules in production Rust and SQLite."""

import csv
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys


ticket = Path(__file__).resolve().parent
workspace = next(parent.parent for parent in ticket.parents if parent.name == ".🧬semio")
inference = workspace / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences"
part = sys.argv[1] if len(sys.argv) > 1 else "32"
fixture = inference / f"🧪️tests/🔬️unit/🧫️fixtures/part{part}-corrected-fields.tsv"
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
runner = generated / f"vdi3805-part{part}-corrections.rs"
binary = runner.with_suffix(".exe")
module = inference / "⚖️checks/📑️corrected-fields/🦀️.rs"
runner.write_text(
    f'#[path = "{module.as_posix()}"]\nmod correction;\n'
    f'const PART: u16 = {int(part)};\n'
    + r"""
use std::io::{self, BufRead};

fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let mut parts = line.split('\t');
        let date = parts.next().unwrap().parse().unwrap();
        let family = parts.next().unwrap();
        let fields: Vec<_> = parts.map(str::to_owned).collect();
        match correction::published_record_fields(PART, family, &fields, date) {
            None => println!("scope"),
            Some(result) if result.invalid.is_empty() => println!("-"),
            Some(result) => println!("{}", result.invalid.iter().map(usize::to_string).collect::<Vec<_>>().join(",")),
        }
    }
}
""",
    encoding="utf-8",
)
rust = os.getenv("VDI_WITNESS_RUSTC")
command = [rust] if rust else ["repo", "tools", "exec", "--light", "rustup", "--", "run", "stable", "rustc"]
subprocess.run([*command, "--edition", "2024", str(runner), "-o", str(binary)], check=True, cwd=workspace)

with fixture.open(encoding="utf-8", newline="") as stream:
    cases = list(csv.DictReader(stream, delimiter="\t"))
requests = []
for case in cases:
    fields = [case["family"], "1"] + [""] * (int(case["field_count"]) - 2)
    for edit in filter(None, case["overrides"].split(";")):
        position, value = edit.split("=", 1)
        fields[int(position) - 1] = value
    requests.append(fields)
observed = subprocess.check_output([binary], text=True, input="".join(
    "\t".join([case["date"], case["family"], *fields]) + "\n" for case, fields in zip(cases, requests)
)).splitlines()
assert len(observed) == len(cases)

setting = [(2, "index"), (3, "text"), (4, "number"), (5, "steps"), *[(p, "number") for p in range(6, 10)]]
rules32 = {
    "710.03": (201907, [(16, "flag"), (17, "component")]),
    "710.04": (201611, [(6, "actuators")]),
    "710.05": (201401, [(11, "record"), (12, "flag")]),
    "710.08": (201904, [(2, "record"), (3, "record"), (4, "short_index"), (5, "short_index")]),
    "710.23": (201904, [(2, "record"), (3, "record"), (4, "multiplier")]),
    "710.31": (201907, setting),
    "710.32": (201907, setting),
    "710.41": (201611, [(position, "retired") for position in range(5, 14)]),
    "710.51": (201401, [(4, "record")]),
    "710.52": (201401, [(2, "record"), (3, "selector"), (4, "selector"), (5, "outlet"), (6, "outlet")]),
}
rules05 = {
    "710.04": (202103, [(2, "record"), (3, "text128")]),
    "710.05": (202103, [(2, "record"), (3, "installation"), (4, "description"), *[(p, "number") for p in range(5, 8)], (8, "text")]),
    "710.06": (202103, [(2, "record"), (3, "direction"), (4, "positive"), (5, "positive")]),
    "710.07": (202103, [(2, "record"), (3, "transfer"), (4, "description"), *[(p, "number") for p in range(5, 8)]]),
    "710.08": (202108, [(2, "record"), *[(p, "number") for p in range(3, 7)], (8, "connection"), (9, "heating")]),
    "710.81": (202108, [(2, "record"), (3, "stage"), (4, "text"), *[(p, "number") for p in range(5, 8)]]),
}
rules = rules05 if part == "05" else rules32
actuator_positions = {
    "710.12": [(4, 11), (5, 12)],
    "710.02": [(11, 21), (12, 22)],
    "710.03": [(4, 26), (8, 27), (9, 28), (10, 29), (11, 30), (12, 31)],
    "710.04": [(4, 10), (5, 11), (9, 12)],
}
with sqlite3.connect(":memory:") as database:
    for case, fields, rust_result in zip(cases, requests, observed):
        family = case["family"]
        expected = case["bad_positions"]
        if part == "24":
            reference = database.execute("""
                WITH cells AS (
                  SELECT key + 1 AS position, trim(value) AS cell FROM json_each(?)
                ), pairs AS (
                  SELECT json_extract(value, '$[0]') AS trigger,
                         json_extract(value, '$[1]') AS description FROM json_each(?)
                )
                SELECT description, COALESCE(detail.cell, '') <> ''
                FROM pairs
                JOIN cells AS source ON source.position = trigger
                LEFT JOIN cells AS detail ON detail.position = description
                WHERE ? >= 202010 AND CASE WHEN json_valid(source.cell) THEN
                  typeof(json_extract(source.cell, '$')) = 'integer'
                  AND json_extract(source.cell, '$') > 99
                  ELSE 0 END
                ORDER BY description
            """, (json.dumps(fields), json.dumps(actuator_positions.get(family, [])), int(case["date"]))).fetchall()
            normalized = (",".join(str(position) for position, valid in reference if not valid) or "-") if reference else "scope"
            assert rust_result == expected == normalized, case
            continue
        if family not in rules or int(case["date"]) < rules[family][0]:
            assert rust_result == expected == "scope", case
            continue
        reference = database.execute("""
            WITH rule AS (
              SELECT json_extract(value, '$[0]') AS pos, json_extract(value, '$[1]') AS kind FROM json_each(?)
            ), source AS (
              SELECT pos, kind, trim(value) AS cell FROM rule LEFT JOIN json_each(?) ON key = pos-1
            )
            SELECT pos FROM source
            WHERE NOT CASE
              WHEN kind = 'retired' THEN COALESCE(cell, '') = ''
              WHEN cell IS NULL THEN 0
              WHEN kind = 'tag' THEN cell = ?
              WHEN kind = 'text128' THEN length(cell) <= 128
              WHEN kind = 'installation' THEN cell IN ('1', '2', '3', '4', '99')
              WHEN kind = 'transfer' THEN cell IN ('1', '2', '99')
              WHEN kind = 'description' THEN cell <> '' OR (SELECT cell <> '99' FROM source WHERE pos = 3)
              WHEN kind = 'direction' THEN cell IN ('1', '2', '3')
              WHEN kind = 'heating' THEN cell IN ('1', '2')
              WHEN kind = 'connection' THEN cell = '' OR replace(cell, ' ', '') IN ('1/N/PE230V', '2/N/PE400V', '3/N/PE400V')
              WHEN kind = 'stage' THEN CASE WHEN json_valid(cell) THEN json_type(cell) = 'integer'
                AND CAST(cell AS INTEGER) BETWEEN -2147483648 AND 2147483647 ELSE 0 END
              WHEN kind = 'flag' THEN cell IN ('0', '1')
              WHEN kind = 'component' THEN cell IN ('1', '2', '3')
              WHEN kind = 'actuators' THEN cell <> '' AND cell NOT GLOB '*[^0-9]*' AND CAST(cell AS INTEGER) BETWEEN 0 AND 100
              WHEN kind = 'selector' THEN cell = '' OR (cell NOT GLOB '*[^0-9]*' AND CAST(cell AS INTEGER) <> 1 AND CAST(cell AS INTEGER) <= 2147483647)
              WHEN kind = 'outlet' THEN cell <> '' AND cell NOT GLOB '*[^0-9]*' AND CAST(cell AS INTEGER) <= 2147483647
              WHEN kind = 'short_index' THEN cell <> '' AND cell NOT GLOB '*[^0-9]*' AND CAST(cell AS INTEGER) BETWEEN 1 AND 999
              WHEN kind IN ('record','multiplier') THEN (cell = '' AND kind = 'multiplier') OR (cell <> '' AND cell NOT GLOB '*[^0-9]*' AND CAST(cell AS INTEGER) BETWEEN 1 AND 2147483647)
              WHEN kind = 'index' THEN cell <> '' AND cell NOT GLOB '*[^0-9]*' AND CAST(cell AS INTEGER) BETWEEN 1 AND 99999
              WHEN kind = 'steps' THEN cell = '' OR (cell NOT GLOB '*[^0-9]*' AND CAST(cell AS INTEGER) <= 2147483647)
              WHEN kind = 'number' THEN CASE WHEN cell = '' THEN 1
                WHEN json_valid(cell) THEN json_type(cell) IN ('integer','real') AND abs(CAST(cell AS REAL)) < 1e999 ELSE 0 END
              WHEN kind = 'positive' THEN CASE WHEN json_valid(cell) THEN json_type(cell) IN ('integer','real')
                AND CAST(cell AS REAL) > 0 AND CAST(cell AS REAL) < 1e999 ELSE 0 END
              ELSE 1 END
            ORDER BY pos
        """, (json.dumps([(1, "tag"), *rules[family][1]]), json.dumps(fields), family)).fetchall()
        assert rust_result == expected == (",".join(str(row[0]) for row in reference) or "-"), case
print(f"Part {part} Rust and SQLite correction results agree for {len(cases)} vectors.")
