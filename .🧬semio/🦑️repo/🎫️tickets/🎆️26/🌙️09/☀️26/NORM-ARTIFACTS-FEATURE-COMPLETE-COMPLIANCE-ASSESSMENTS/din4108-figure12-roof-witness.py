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
fixture = branch / "under-rafter-roof.tsv"
compiler = witness_compiler(sys.argv[1:])
generated = Path(__file__).resolve().parent / "🗑️generated"
generated.mkdir(exist_ok=True)
program = "#[path = " + json.dumps(source.as_posix(), ensure_ascii=False) + "] mod roof;\n" + r'''
fn main() {
    let source = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    for row in source.lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let number = |column: usize| c[column].parse::<f64>().unwrap_or(f64::NAN);
        let status = match roof::under_rafter_roof_limits(number(0), number(1), number(2)) {
            Some(true) => "pass", Some(false) => "fail", None => "unverified",
        };
        println!("{status}");
    }
}
'''
with TemporaryDirectory(dir=generated) as output:
    driver = Path(output) / "main.rs"
    binary = Path(output) / "under-rafter-roof.exe"
    driver.write_text(program, encoding="utf-8")
    subprocess.run(compiler + ["--edition", "2021", "-Awarnings", str(driver), "-o", str(binary)], check=True)
    actual = subprocess.check_output([str(binary), str(fixture)], text=True).splitlines()
rows = [row.split("\t") for row in fixture.read_text(encoding='utf-8').splitlines()[1:]]
assert len(actual) == len(rows)
db = sqlite3.connect(":memory:")
value = lambda text: float(text) if text else None
for (*numbers, expected), observed in zip(rows, actual):
    oracle, = db.execute("""
        WITH e(outboard,insulation,share) AS (VALUES (?,?,?)),
        facts AS (SELECT IIF(outboard >= 0, outboard <= 0.5, NULL)
                      AND IIF(insulation >= 0, insulation >= 1500, NULL)
                      AND IIF(share BETWEEN 0 AND 100, share <= 20, NULL) AS meets FROM e)
        SELECT CASE meets WHEN 1 THEN 'pass' WHEN 0 THEN 'fail' ELSE 'unverified' END FROM facts
    """, tuple(map(value, numbers))).fetchone()
    assert observed == oracle == expected, (numbers, observed, oracle, expected)
print(f"Production Rust and SQLite agree on {len(rows)} Figure 12 roof cases.")
