from pathlib import Path
from tempfile import TemporaryDirectory
import json
import sqlite3
import subprocess
import sys

sys.dont_write_bytecode = True
from din4108_witness_compiler import witness_compiler

branch = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/💧️part-3-moisture/📐️cases").resolve()
fixture = branch / "above-structure-roof.tsv"
compiler = witness_compiler(sys.argv[1:])
generated = Path(__file__).resolve().parent / "🗑️generated"
generated.mkdir(exist_ok=True)
program = "#[path = " + json.dumps((branch / "🦀️.rs").as_posix(), ensure_ascii=False) + "] mod roof;\n" + r'''
fn main() {
    let source = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let status = |value| match value { Some(true) => "pass", Some(false) => "fail", None => "unverified" };
    for row in source.lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let number = |column: usize| c[column].parse::<f64>().unwrap_or(f64::NAN);
        let [vapour, timber, share] = roof::above_structure_roof_limits(c[0], number(1), number(2), c[3], number(4));
        let waterproofing = match c[5] {
            "green-or-bedded" => match roof::above_structure_waterproofing(number(6), number(2)) {
                Some(true) => "pass", Some(false) => "warning", None => "unverified",
            },
            "other" => "not-applicable",
            _ => "unverified",
        };
        println!("{}\t{}\t{}\t{}", status(vapour), status(timber), status(share), waterproofing);
    }
}
'''
with TemporaryDirectory(dir=generated) as output:
    driver = Path(output) / "main.rs"
    binary = Path(output) / "above-structure-roof.exe"
    driver.write_text(program, encoding="utf-8")
    subprocess.run(compiler + ["--edition", "2021", "-Awarnings", str(driver), "-o", str(binary)], check=True)
    actual = subprocess.check_output([str(binary), str(fixture)], text=True).splitlines()
rows = [row.split("\t") for row in fixture.read_text(encoding='utf-8').splitlines()[1:]]
assert len(actual) == len(rows)
db = sqlite3.connect(":memory:")
value = lambda text: float(text) if text else None
labels = {1: "pass", 0: "fail", None: "unverified"}
for (route, layer, insulation, timber, share, cover, waterproofing, *expected), observed in zip(rows, actual):
    oracle = db.execute("""
        WITH e(route,layer,insulation,timber,share,cover,waterproofing) AS (VALUES (?,?,?,?,?,?,?))
        SELECT CASE route WHEN 'fully-bonded' THEN 1 WHEN 'layer' THEN IIF(layer >= 0,layer >= 100,NULL)
                          WHEN 'tight-insulation' THEN IIF(insulation >= 0,insulation >= 1500,NULL) END,
               CASE timber WHEN 'detailing' THEN 1 WHEN 'none' THEN 1 WHEN 'structural' THEN 0 END,
               IIF(share BETWEEN 0 AND 100, share <= 20, NULL),
               CASE WHEN cover='other' THEN 'not-applicable'
                    WHEN cover='green-or-bedded' AND waterproofing >= 0 THEN
                        CASE WHEN waterproofing >= 100 OR insulation >= 1500 THEN 'pass'
                             WHEN insulation BETWEEN 0 AND 1500 THEN 'warning'
                             ELSE 'unverified' END
                    ELSE 'unverified' END
        FROM e
    """, (route, value(layer), value(insulation), timber, value(share), cover, value(waterproofing))).fetchone()
    assert observed.split("\t") == [labels[x] for x in oracle[:3]] + [oracle[3]] == expected, (route, layer, insulation, timber, share, observed, oracle)
print(f"Production Rust and SQLite agree on {len(rows)} Figure 13 cases and all four results.")
