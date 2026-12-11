from pathlib import Path
from tempfile import TemporaryDirectory
import json
import sqlite3
import subprocess
import sys

sys.dont_write_bytecode = True
from din4108_witness_compiler import witness_compiler

branch = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/💧️part-3-moisture/📐️cases").resolve()
fixture = branch / "timber-frame-wall.tsv"
compiler = witness_compiler(sys.argv[1:])
generated = Path(__file__).resolve().parent / "🗑️generated"
generated.mkdir(exist_ok=True)
program = "#[path = " + json.dumps((branch / "🦀️.rs").as_posix(), ensure_ascii=False) + "] mod rules;\n" + r'''
fn main() {
    let source = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    for row in source.lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let n = |column: usize| c[column].parse::<f64>().unwrap_or(f64::NAN);
        let evidence = |column: usize| match c[column] { "yes" => Some(true), "no" => Some(false), _ => None };
        let status = match rules::timber_frame_wall_limits(c[0], evidence(1), evidence(2), evidence(3), n(4), n(5)) {
            Some(true) => "pass", Some(false) => "fail", None => "unverified",
        };
        println!("{status}");
    }
}
'''
with TemporaryDirectory(dir=generated) as output:
    driver = Path(output) / "main.rs"
    binary = Path(output) / "timber-frame-wall.exe"
    driver.write_text(program, encoding="utf-8")
    subprocess.run(compiler + ["--edition", "2021", "-Awarnings", str(driver), "-o", str(binary)], check=True)
    actual = subprocess.check_output([str(binary), str(fixture)], text=True).splitlines()
rows = [row.split("\t") for row in fixture.read_text(encoding='utf-8').splitlines()[1:]]
assert len(actual) == len(rows)
db = sqlite3.connect(":memory:")
value = lambda text: float(text) if text else None
evidence = {"yes": 1, "no": 0, "": None}
labels = {1: "pass", 0: "fail", None: "unverified"}
for (route, airtight, rain, airflow, r, sd, expected), observed in zip(rows, actual):
    oracle, = db.execute("""
        WITH e(route,airtight,rain,airflow,r,sd) AS (VALUES (?,?,?,?,?,?))
        SELECT airtight AND CASE route
                            WHEN 'infill' THEN IIF(sd >= 0,sd BETWEEN 1 AND 2,NULL)
                            WHEN 'interior' THEN rain AND airflow AND
                                 CASE WHEN r > 1 THEN 0 WHEN r BETWEEN 0 AND 0.5 THEN 1
                                      WHEN r > 0.5 THEN IIF(sd >= 0,sd BETWEEN 1 AND 2,NULL) END
                            WHEN 'plastered' THEN IIF(sd >= 0,sd <= 2,NULL)
                            WHEN 'ventilated' THEN 1 END
        FROM e
    """, (route, evidence[airtight], evidence[rain], evidence[airflow], value(r), value(sd))).fetchone()
    assert observed == labels[oracle] == expected, (route, airtight, rain, airflow, r, sd, observed, oracle, expected)
print(f"Production Rust and SQLite agree on {len(rows)} timber-frame wall cases.")
