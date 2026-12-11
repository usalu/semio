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
fixture = branch / "inverted-roof.tsv"
compiler = witness_compiler(sys.argv[1:])
generated = Path(__file__).resolve().parent / "🗑️generated"
generated.mkdir(exist_ok=True)
module = json.dumps(source.as_posix(), ensure_ascii=False)
program = "#[path = " + module + "] mod roof;\n" + r'''
fn main() {
    let source = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    for line in source.lines().skip(1) {
        let mut columns = line.split('\t');
        let mut number = || columns.next().unwrap().parse::<f64>().unwrap_or(f64::NAN);
        let status = match roof::inverted_roof_resistance(number(), number()) {
            Some(roof::InvertedRoofResistance::Light { meets_minimum: true }) => "pass",
            Some(roof::InvertedRoofResistance::Light { meets_minimum: false }) => "fail",
            Some(roof::InvertedRoofResistance::Heavy) => "not-applicable",
            None => "unverified",
        };
        println!("{status}");
    }
}
'''
with TemporaryDirectory(dir=generated) as output:
    driver = Path(output) / "main.rs"
    binary = Path(output) / "inverted-roof.exe"
    driver.write_text(program, encoding="utf-8")
    subprocess.run(compiler + ["--edition", "2021", "-Awarnings", str(driver), "-o", str(binary)], check=True)
    actual = subprocess.check_output([str(binary), str(fixture)], text=True).splitlines()
rows = [row.split("\t") for row in fixture.read_text(encoding='utf-8').splitlines()[1:]]
assert len(actual) == len(rows)
db = sqlite3.connect(":memory:")
for (mass, resistance, expected), observed in zip(rows, actual):
    oracle, = db.execute("""
        WITH evidence(mass,resistance) AS (VALUES (?,?))
        SELECT CASE WHEN mass IS NULL OR mass <= 0 THEN 'unverified'
                    WHEN mass >= 250 THEN 'not-applicable'
                    WHEN resistance IS NULL OR resistance < 0 THEN 'unverified'
                    WHEN resistance >= 0.15 THEN 'pass' ELSE 'fail' END
        FROM evidence
    """, (float(mass) if mass else None, float(resistance) if resistance else None)).fetchone()
    assert observed == oracle == expected, (mass, resistance, observed, oracle, expected)
print(f"Production Rust and SQLite agree on {len(rows)} inverted-roof cases.")
