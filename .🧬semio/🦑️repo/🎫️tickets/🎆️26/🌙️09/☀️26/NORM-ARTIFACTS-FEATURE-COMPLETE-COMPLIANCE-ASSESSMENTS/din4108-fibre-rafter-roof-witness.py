from pathlib import Path
from tempfile import TemporaryDirectory
import json
import sqlite3
import subprocess
import sys

sys.dont_write_bytecode = True
from din4108_witness_compiler import witness_compiler

branch = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/💧️part-3-moisture/📐️cases").resolve()
fixture = branch / "fibre-rafter-roof.tsv"
compiler = witness_compiler(sys.argv[1:])
generated = Path(__file__).resolve().parent / "🗑️generated"
generated.mkdir(exist_ok=True)
program = "#[path = " + json.dumps((branch / "🦀️.rs").as_posix(), ensure_ascii=False) + "] mod roof;\n" + r'''
fn main() {
    let source = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    for row in source.lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let n = |column: usize| c[column].parse::<f64>().unwrap_or(f64::NAN);
        let colour = match c[8] { "medium-dark" => Some(true), "light" => Some(false), _ => None };
        let status = match roof::fibre_rafter_roof_limits(c[0], c[1], n(2), n(3), n(4), n(5), n(6), n(7), colour) {
            Some(true) => "pass", Some(false) => "fail", None => "unverified",
        };
        println!("{status}");
    }
}
'''
with TemporaryDirectory(dir=generated) as output:
    driver = Path(output) / "main.rs"
    binary = Path(output) / "fibre-rafter-roof.exe"
    driver.write_text(program, encoding="utf-8")
    subprocess.run(compiler + ["--edition", "2021", "-Awarnings", str(driver), "-o", str(binary)], check=True)
    actual = subprocess.check_output([str(binary), str(fixture)], text=True).splitlines()
rows = [row.split("\t") for row in fixture.read_text(encoding='utf-8').splitlines()[1:]]
assert len(actual) == len(rows)
db = sqlite3.connect(":memory:")
db.executescript("CREATE TABLE limits(id,max_r,min_sd,wants_gap); INSERT INTO limits VALUES ('6',5.2,2.0,0),('7',3.0,0.1,1);")
value = lambda text: float(text) if text else None
for (figure, underlay, *remainder), observed in zip(rows, actual):
    *numbers, cover, expected = remainder
    oracle, = db.execute("""
        WITH e(figure,underlay,outer_sd,above_r,air_sd,gap,inside_r,inside_sd,cover) AS (VALUES (?,?,?,?,?,?,?,?,?)),
        facts AS (SELECT IIF(id IS NOT NULL,
            CASE underlay WHEN 'absent' THEN 1 WHEN 'present' THEN IIF(outer_sd >= 0,outer_sd <= 0.2,NULL) END
            AND IIF(above_r >= 0,above_r >= 1.6,NULL)
            AND IIF(air_sd >= 0,air_sd <= 0.1,NULL)
            AND (wants_gap = 0 OR IIF(gap > 0,gap <= 0.08,NULL))
            AND IIF(inside_r >= 0,inside_r <= max_r,NULL)
            AND IIF(inside_sd >= 0,inside_sd >= min_sd,NULL)
            AND CASE cover WHEN 'medium-dark' THEN 1 WHEN 'light' THEN 0 END,NULL) AS meets
            FROM e LEFT JOIN limits ON figure=id)
        SELECT CASE meets WHEN 1 THEN 'pass' WHEN 0 THEN 'fail' ELSE 'unverified' END FROM facts
    """, (figure, underlay, *map(value, numbers), cover)).fetchone()
    assert observed == oracle == expected, (figure, underlay, numbers, cover, observed, oracle, expected)
print(f"Production Rust and SQLite agree on {len(rows)} Figures 6 and 7 roof cases.")
