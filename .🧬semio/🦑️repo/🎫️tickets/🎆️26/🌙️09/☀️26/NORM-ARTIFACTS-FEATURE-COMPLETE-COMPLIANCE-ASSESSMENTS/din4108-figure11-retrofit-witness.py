from pathlib import Path
from tempfile import TemporaryDirectory
import json
import sqlite3
import subprocess
import sys

sys.dont_write_bytecode = True
from din4108_witness_compiler import witness_compiler

branch = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/💧️part-3-moisture/📐️cases").resolve()
source = branch / "🦀️.rs"
fixture = branch / "retrofit-roof.tsv"
compiler = witness_compiler(sys.argv[1:])
generated = Path(__file__).resolve().parent / "🗑️generated"
generated.mkdir(exist_ok=True)
program = "#[path = " + json.dumps(source.as_posix(), ensure_ascii=False) + "] mod roof;\n" + r'''
fn main() {
    let source = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    for row in source.lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let number = |column: usize| c[column].parse::<f64>().unwrap_or(f64::NAN);
        let colour = match c[4] { "medium-dark" => Some(true), "light" => Some(false), _ => None };
        let compression = match c[7] { "yes" => Some(true), "no" => Some(false), _ => None };
        let status = match roof::retrofit_roof_layers(number(0), number(1), number(2), number(3), colour, c[5], number(6), compression) {
            Some(true) => "pass", Some(false) => "fail", None => "unverified",
        };
        println!("{status}");
    }
}
'''
with TemporaryDirectory(dir=generated) as output:
    driver = Path(output) / "main.rs"
    binary = Path(output) / "retrofit-roof.exe"
    driver.write_text(program, encoding="utf-8")
    subprocess.run(compiler + ["--edition", "2021", "-Awarnings", str(driver), "-o", str(binary)], check=True)
    actual = subprocess.check_output([str(binary), str(fixture)], text=True).splitlines()
rows = [row.split("\t") for row in fixture.read_text(encoding='utf-8').splitlines()[1:]]
assert len(actual) == len(rows)
db = sqlite3.connect(":memory:")
value = lambda text: float(text) if text else None
for (*numbers, colour, material, thickness, compression, expected), observed in zip(rows, actual):
    oracle, = db.execute("""
        WITH e(underlay, boards, wool, rafters, colour, material, thickness, compression) AS (VALUES (?,?,?,?,?,?,?,?)),
        facts AS (SELECT IIF(underlay >= 0, underlay <= 0.5, NULL)
                      AND IIF(boards > 0, boards <= 0.024, NULL)
                      AND IIF(wool > 0, wool BETWEEN 0.12 AND 0.20, NULL)
                      AND IIF(rafters > 0, rafters BETWEEN 0.12 AND 0.20, NULL)
                      AND CASE colour WHEN 'medium-dark' THEN 1 WHEN 'light' THEN 0 END
                      AND CASE material WHEN 'fibre' THEN 1 WHEN 'foam' THEN IIF(thickness > 0, thickness >= 0.05,NULL) END
                      AND CASE compression WHEN 'yes' THEN 1 WHEN 'no' THEN 0 END AS meets FROM e)
        SELECT CASE meets WHEN 1 THEN 'pass' WHEN 0 THEN 'fail' ELSE 'unverified' END FROM facts
    """, (*map(value, numbers), colour, material, value(thickness), compression)).fetchone()
    assert observed == oracle == expected, (numbers, colour, observed, oracle, expected)
print(f"Production Rust and SQLite agree on {len(rows)} Figure 11 retrofit cases.")
