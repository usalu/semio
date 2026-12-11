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
fixture = branch / "joist-roof.tsv"
compiler = witness_compiler(sys.argv[1:])
generated = Path(__file__).resolve().parent / "🗑️generated"
generated.mkdir(exist_ok=True)
program = "#[path = " + json.dumps(source.as_posix(), ensure_ascii=False) + "] mod roof;\n" + r'''
fn main() {
    let source = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let status = |value| match value { Some(true) => "pass", Some(false) => "fail", None => "unverified" };
    for row in source.lines().skip(1) {
        let columns: Vec<_> = row.split('\t').collect();
        let number = |column: usize| columns[column].parse::<f64>().unwrap_or(f64::NAN);
        let cover = match columns[2] { "present" => Some(true), "absent" => Some(false), _ => None };
        let [height, share] = roof::joist_roof_limits(number(0), number(1), cover, number(3));
        let [layer2, layer4] = roof::joist_roof_diffusion(number(4), number(5), number(6), !columns[7].trim().is_empty());
        println!("{}\t{}\t{}\t{}", status(height), status(share), status(layer2), status(layer4));
    }
}
'''
with TemporaryDirectory(dir=generated) as output:
    driver = Path(output) / "main.rs"
    binary = Path(output) / "joist-roof.exe"
    driver.write_text(program, encoding="utf-8")
    subprocess.run(compiler + ["--edition", "2021", "-Awarnings", str(driver), "-o", str(binary)], check=True)
    actual = subprocess.check_output([str(binary), str(fixture)], text=True).splitlines()
rows = [row.split("\t") for row in fixture.read_text(encoding='utf-8').splitlines()[1:]]
assert len(actual) == len(rows)
db = sqlite3.connect(":memory:")
value = lambda text: float(text) if text else None
for (height, share, cover, absorptance, layer2, layer4, layer3, record, height_expected, share_expected, layer2_expected, layer4_expected), observed in zip(rows, actual):
    oracle = db.execute("""
        WITH e(h,s,c,a) AS (VALUES (?,?,?,?)),
        facts AS (SELECT IIF(h > 0, h, NULL) AS height, s AS share,
                         CASE c WHEN 'absent' THEN 1 WHEN 'present' THEN 0 END AS uncovered,
                         IIF(a BETWEEN 0 AND 1, a >= 0.9, NULL) AS high_absorptance FROM e)
        SELECT CASE WHEN height <= 10 THEN 'pass' WHEN height > 10 THEN 'fail' ELSE 'unverified' END,
               CASE WHEN share BETWEEN 0 AND 50 THEN 'pass'
                    WHEN share > 60 AND share <= 100 THEN 'fail'
                    WHEN share > 50 AND share <= 60 THEN
                        CASE (height <= 8) AND uncovered AND high_absorptance
                        WHEN 1 THEN 'pass' WHEN 0 THEN 'fail' ELSE 'unverified' END
                    ELSE 'unverified' END
        FROM facts
    """, (value(height), value(share), cover, value(absorptance))).fetchone()
    layers = db.execute("""
        WITH evidence(l2,l4,l3,record) AS (VALUES (?,?,?,?)), values_to_test(layer) AS (SELECT l2 FROM evidence UNION ALL SELECT l4 FROM evidence)
        SELECT CASE WHEN layer IS NULL OR layer < 0 THEN 'unverified' WHEN layer >= 100 THEN 'pass'
                    WHEN l3 IS NULL OR l3 < 0 OR trim(record) = '' THEN 'unverified'
                    WHEN l3 >= 1500 THEN 'pass' ELSE 'fail' END
        FROM values_to_test CROSS JOIN evidence
    """, (value(layer2), value(layer4), value(layer3), record)).fetchall()
    expected = (height_expected, share_expected, layer2_expected, layer4_expected)
    assert tuple(observed.split("\t")) == oracle + tuple(row[0] for row in layers) == expected, (observed, oracle, layers, expected)
print(f"Production Rust and SQLite agree on {len(rows)} Figure 14 roof cases and all four results.")
