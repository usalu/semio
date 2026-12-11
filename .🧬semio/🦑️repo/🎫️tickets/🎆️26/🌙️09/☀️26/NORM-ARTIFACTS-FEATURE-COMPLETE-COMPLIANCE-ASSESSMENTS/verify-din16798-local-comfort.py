"""🌡️ Check the production DIN Table NA.4 reference and boundary values against SQLite."""

import csv
from pathlib import Path
import sqlite3
import subprocess

ticket = Path(__file__).resolve().parent
workspace = next(parent.parent for parent in ticket.parents if parent.name == ".🧬semio")
artifact = next(workspace.glob("✏️s/🔌️plugins/📕️norm/*/🌬️din16798/🏅*/🔖*/🪆*/✳*"))
module = artifact / "🧬️schema/💡️inferences/⚖️checks/🌡️local-comfort/🦀️.rs"
fixtures = artifact / "🧪️tests/🧫️fixtures/🌡️local-comfort"
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
source = generated / "din16798-local-comfort.rs"
binary = source.with_suffix(".exe")
module_path = Path("../" * len(generated.relative_to(workspace).parts)) / module.relative_to(workspace)
source.write_text(r'''
#[derive(Clone, Copy)]
enum ComfortCategory { I, II, III, IV }
#[path = "MODULE_PATH"] mod design;
use design::{LocalComfortOutcome, german_local_comfort_design};
use std::io::{self, BufRead};

fn main() {
    use ComfortCategory::*;
    if std::env::args().nth(1).as_deref() == Some("table") {
        assert!(german_local_comfort_design(IV).is_none());
        for category in [I, II, III] {
            let limits = german_local_comfort_design(category).unwrap();
            let [floor_min, floor_max] = limits.floor_range_c;
            let [warm_ceiling, cool_wall, cool_ceiling, warm_wall] = limits.radiant_limits_k;
            let values = [limits.draught_limit_percent, limits.winter_speed_limit_m_s, limits.summer_speed_limit_m_s,
                limits.vertical_discomfort_percent, limits.vertical_difference_limit_k, limits.floor_discomfort_percent,
                floor_min, floor_max, limits.radiant_discomfort_percent, warm_ceiling, cool_wall, cool_ceiling, warm_wall];
            println!("{}", values.map(|v| v.to_string()).join("\\t"));
        }
        return;
    }
    let table = german_local_comfort_design(II).unwrap();
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let parts: Vec<_> = line.split('\\t').collect();
        let value = parts[1].parse().ok();
        let result = match parts[0] {
            "vertical" => table.vertical(value, parts[2].parse().ok()),
            "floor" => table.floor(value),
            criterion => {
                let index = ["warm-ceiling","cool-wall","cool-ceiling","warm-wall"].iter().position(|v| *v == criterion).unwrap();
                let mut values = [None; 4];
                values[index] = value;
                table.radiant(values)[index]
            }
        };
        println!("{}", match result {
            LocalComfortOutcome::Within => "within",
            LocalComfortOutcome::Outside => "outside",
            LocalComfortOutcome::Unverified => "unverified",
        });
    }
}
'''.replace("MODULE_PATH", module_path.as_posix()), encoding="utf-8")
subprocess.run(
    ["repo", "tools", "exec", "--light", "rustc", "--", "--edition", "2024",
     str(source), "-o", str(binary)], check=True, cwd=workspace,
)

with (fixtures / "📋️na4.tsv").open(newline="", encoding="utf-8") as file:
    rows = list(csv.DictReader(file, delimiter="\t"))
rust_rows = subprocess.check_output([binary, "table"], text=True).splitlines()
for category, line in zip(["I", "II", "III"], rust_rows, strict=True):
    assert [float(row[category]) for row in rows] == [float(value) for value in line.split("\t")]

with (fixtures / "📋️boundaries.tsv").open(newline="", encoding="utf-8") as file:
    cases = list(csv.DictReader(file, delimiter="\t"))
data = "".join(f'{case["criterion"]}\t{case["value"]}\t{case["ankleC"]}\n' for case in cases)
outcomes = subprocess.check_output([binary], text=True, input=data).splitlines()
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE limit_row(criterion TEXT PRIMARY KEY, category_ii REAL)")
    db.executemany("INSERT INTO limit_row VALUES (?,?)", [
        (row["criterion"], float(row["II"])) for row in rows
    ])
    for case, actual in zip(cases, outcomes, strict=True):
        criterion = case["criterion"]
        value = float(case["value"]) if case["value"] else None
        ankle = float(case["ankleC"]) if case["ankleC"] else None
        expected, = db.execute("""
            WITH evidence(criterion, value, ankle) AS (VALUES (?, ?, ?))
            SELECT CASE
                WHEN value IS NULL THEN 'unverified'
                WHEN criterion = 'vertical' AND
                    (ankle IS NULL OR min(ankle,value) < -273.15 OR value < ankle) THEN 'unverified'
                WHEN criterion = 'vertical' AND value-ankle <=
                    (SELECT category_ii FROM limit_row WHERE criterion='vertical-difference') THEN 'within'
                WHEN criterion = 'vertical' THEN 'outside'
                WHEN criterion = 'floor' AND value < -273.15 THEN 'unverified'
                WHEN criterion = 'floor' AND value BETWEEN
                    (SELECT category_ii FROM limit_row WHERE criterion='floor-minimum') AND
                    (SELECT category_ii FROM limit_row WHERE criterion='floor-maximum') THEN 'within'
                WHEN criterion = 'floor' THEN 'outside'
                WHEN value < 0 THEN 'unverified'
                WHEN value < (SELECT category_ii FROM limit_row WHERE limit_row.criterion=evidence.criterion) THEN 'within'
                ELSE 'outside' END FROM evidence
        """, (criterion, value, ankle)).fetchone()
        assert actual == expected == case["expected"], (case, actual, expected)
print(f"Verified {len(rows)} DIN Table NA.4 rows across three categories and {len(cases)} independent SQLite assessment vectors.")
