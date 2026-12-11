from pathlib import Path
from tempfile import TemporaryDirectory
import json
import sqlite3
import subprocess
import sys

sys.dont_write_bytecode = True
from din4108_witness_compiler import witness_compiler

branch = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/💧️part-3-moisture/📐️cases").resolve()
fixture = branch / "timber-wall-layers.tsv"
compiler = witness_compiler(sys.argv[1:])
generated = Path(__file__).resolve().parent / "🗑️generated"
generated.mkdir(exist_ok=True)
program = "#[path = " + json.dumps((branch / "🦀️.rs").as_posix(), ensure_ascii=False) + "] mod rules;\n" + r'''
fn main() {
    let source = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    for row in source.lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let n = |column: usize| c[column].parse::<f64>().unwrap_or(f64::NAN);
        let wall = rules::TimberWallLayers {
            route: c[0], outboard_basis: c[1], inboard_sd: n(2), outboard_sd: n(3), protective_sd: n(4),
            joints_protected: match c[5] { "yes" => Some(true), "no" => Some(false), _ => None },
        };
        let status = match rules::timber_wall_layer_limits(wall) {
            Some(true) => "pass", Some(false) => "fail", None => "unverified",
        };
        println!("{status}");
    }
}
'''
with TemporaryDirectory(dir=generated) as output:
    driver = Path(output) / "main.rs"
    binary = Path(output) / "timber-wall-layers.exe"
    driver.write_text(program, encoding="utf-8")
    subprocess.run(compiler + ["--edition", "2021", "-Awarnings", str(driver), "-o", str(binary)], check=True)
    actual = subprocess.check_output([str(binary), str(fixture)], text=True).splitlines()
rows = [row.split("\t") for row in fixture.read_text(encoding="utf-8").splitlines()[1:]]
assert len(actual) == len(rows)
db = sqlite3.connect(":memory:")
value = lambda text: float(text) if text else None
labels = {1: "pass", 0: "fail", None: "unverified"}
for (route, basis, inside, outside, protection, joints, expected), observed in zip(rows, actual):
    oracle, = db.execute("""
        WITH e(route,basis,inside,outside,protection,joints) AS (VALUES (?,?,?,?,?,?)),
        facts AS (SELECT route, IIF(inside >= 0, inside >= 2, NULL) AS inboard,
                         IIF(outside >= 0, outside <= 0.3, NULL) AS outside,
                         IIF(protection >= 0, protection, NULL) AS protection,
                         CASE basis WHEN 'diffusion-open' THEN IIF(outside >= 0, outside <= 0.3,NULL)
                                    WHEN 'documented-product' THEN 1 END AS material,
                         CASE joints WHEN 'yes' THEN 1 WHEN 'no' THEN 0 END AS joints
                  FROM e)
        SELECT joints AND inboard AND CASE route
                            WHEN 'cladding' THEN material
                            WHEN 'small-elements' THEN material AND protection <= 0.3
                            WHEN 'etics-interior' THEN protection <= 0.7
                            WHEN 'etics-both' THEN outside AND protection <= 0.7 END
        FROM facts
    """, (route, basis, value(inside), value(outside), value(protection), joints)).fetchone()
    assert observed == labels[oracle] == expected, (route, basis, inside, outside, protection, joints, observed, oracle, expected)
print(f"Production Rust and SQLite agree on {len(rows)} timber wall layer cases.")
