from pathlib import Path
from tempfile import TemporaryDirectory
import json
import sqlite3
import subprocess
import sys

sys.dont_write_bytecode = True
from din4108_witness_compiler import witness_compiler

branch = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/💧️part-3-moisture/📐️cases").resolve()
fixture = branch / "foam-rafter-roof.tsv"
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
        let roof = roof::FoamRafterRoof {
            figure: c[0], cavity_material: c[1], exterior_sd: n(2), foam_sd: n(3),
            foam_thickness: n(4), cavity_r: n(5), cavity_r_share: n(6),
            medium_or_dark: match c[7] { "medium-dark" => Some(true), "light" => Some(false), _ => None },
            rafters_exposed: match c[8] { "visible" => Some(true), "concealed" => Some(false), _ => None },
        };
        println!("{}", roof::foam_rafter_roof_limits(roof).map(status).join("\t"));
    }
}
'''
with TemporaryDirectory(dir=generated) as output:
    driver = Path(output) / "main.rs"
    binary = Path(output) / "foam-rafter-roof.exe"
    driver.write_text(program, encoding="utf-8")
    subprocess.run(compiler + ["--edition", "2021", "-Awarnings", str(driver), "-o", str(binary)], check=True)
    actual = subprocess.check_output([str(binary), str(fixture)], text=True).splitlines()
rows = [row.split("\t") for row in fixture.read_text(encoding='utf-8').splitlines()[1:]]
assert len(actual) == len(rows)
db = sqlite3.connect(":memory:")
db.executescript("""
    CREATE TABLE limits(id,material,r);
    INSERT INTO limits VALUES ('8','mineral-wool',5.7),('8','wood-fibre',5.2),
                              ('9','mineral-wool',5.2),('9','wood-fibre',4.0),
                              ('10','mineral-wool',4.0),('10','wood-fibre',4.0);
""")
labels = {1: "pass", 0: "fail", None: "unverified"}
value = lambda text: float(text) if text else None
for row, observed in zip(rows, actual):
    figure, material, *remainder = row
    *numbers, cover, rafters, ext, thickness, cavity, colour = remainder
    oracle = db.execute("""
        WITH e(figure,mat,outer_sd,foam_sd,foam_t,cavity_r,share,cover,rafters) AS (VALUES (?,?,?,?,?,?,?,?,?)),
        facts AS (SELECT figure,
          IIF(outer_sd >= 0, (outer_sd <= 0.5 OR
              (outer_sd <= 25 AND IIF(foam_sd >= 0,foam_sd >= 1500,NULL))),NULL) AS exterior,
          IIF(foam_t >= 0,foam_t >= 0.08,NULL) AS thickness,
          IIF(cavity_r >= 0,cavity_r <= r,NULL) AS cavity,
          (CASE cover WHEN 'medium-dark' THEN 1 WHEN 'light' THEN 0 END
              OR IIF(share BETWEEN 0 AND 100,share <= 20,NULL)
              OR IIF(figure='10',CASE rafters WHEN 'visible' THEN 1 WHEN 'concealed' THEN 0 END,0)) AS colour
          FROM e LEFT JOIN limits ON figure=id AND mat=material)
        SELECT IIF(figure IN ('8','9','10'),exterior,NULL), IIF(figure IN ('8','9','10'),thickness,NULL),
               IIF(figure IN ('8','9','10'),cavity,NULL), IIF(figure IN ('8','9','10'),colour,NULL)
        FROM facts
    """, (figure, material, *map(value, numbers), cover, rafters)).fetchone()
    assert observed.split("\t") == [labels[x] for x in oracle] == [ext, thickness, cavity, colour], (row, observed, oracle)
print(f"Production Rust and SQLite agree on {len(rows)} rigid-foam roof cases and all four criteria.")
