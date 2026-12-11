from pathlib import Path
from tempfile import TemporaryDirectory
import json
import sqlite3
import subprocess
import sys

sys.dont_write_bytecode = True
from din4108_witness_compiler import witness_compiler

branch = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/💧️part-3-moisture/📐️cases").resolve()
fixture = branch / "foam-roof-diffusion.tsv"
compiler = witness_compiler(sys.argv[1:])
generated = Path(__file__).resolve().parent / "🗑️generated"
generated.mkdir(exist_ok=True)
program = "#[path = " + json.dumps((branch / "🦀️.rs").as_posix(), ensure_ascii=False) + "] mod roof;\n" + r'''
fn main() {
    let source = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let status = |value| match value { Some(true) => "pass", Some(false) => "fail", None => "unverified" };
    for row in source.lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let n = |column: usize| c[column].parse::<f64>().unwrap_or(f64::NAN);
        println!("{}", roof::foam_roof_diffusion_limits(c[0], c[1], n(2), n(3), n(4)).map(status).join("\t"));
    }
}
'''
with TemporaryDirectory(dir=generated) as output:
    driver = Path(output) / "main.rs"
    binary = Path(output) / "foam-roof-diffusion.exe"
    driver.write_text(program, encoding="utf-8")
    subprocess.run(compiler + ["--edition", "2021", "-Awarnings", str(driver), "-o", str(binary)], check=True)
    actual = subprocess.check_output([str(binary), str(fixture)], text=True).splitlines()
rows = [row.split("\t") for row in fixture.read_text(encoding='utf-8').splitlines()[1:]]
assert len(actual) == len(rows)
db = sqlite3.connect(":memory:")
labels = {1: "pass", 0: "fail", None: "unverified"}
value = lambda text: float(text) if text else None
for (figure, mode, air, lining, share, *expected), observed in zip(rows, actual):
    oracle = db.execute("""
        WITH e(figure,mode,air,lining,share) AS (VALUES (?,?,?,?,?))
        SELECT CASE WHEN figure = '8' AND mode = 'constant' AND air >= 0 THEN air BETWEEN 2 AND 10
                    WHEN figure IN ('9','10') AND air >= 0 THEN air >= 2 END,
               IIF(figure IN ('9','10') AND lining >= 0, lining BETWEEN 0.1 AND 10,NULL),
               IIF(figure = '10' AND share BETWEEN 0 AND 100, share <= 20,NULL)
        FROM e
    """, (figure, mode, *map(value, (air, lining, share)))).fetchone()
    outcomes = ["unverified" if label in ("-", "info") else label for label in expected]
    assert observed.split("\t") == [labels[x] for x in oracle] == outcomes, (figure, mode, observed, oracle, outcomes)
print(f"Production Rust and SQLite agree on {len(rows)} rigid-foam roof diffusion cases.")
