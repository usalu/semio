from pathlib import Path
import math
import re
import sqlite3
import subprocess
import sys
import tempfile

ticket, source, rustc = map(Path, sys.argv[1:])
fixture = ticket / "en1993-case-pressure.tsv"
function = re.search(r"pub fn plate_lateral_pressure_stress\([^\n]+\n.*?\n}", source.read_text(), re.S)[0]
rows = [tuple(map(float, line.split("\t"))) for line in fixture.read_text().splitlines()[1:]]
connection = sqlite3.connect(":memory:")
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as work:
    harness = Path(work) / "plate.rs"
    binary = Path(work) / "plate"
    harness.write_text(function + """
fn main() {
    let a: Vec<_> = std::env::args().skip(1).map(|v| v.parse::<f64>().unwrap()).collect();
    for row in a.chunks_exact(4) {
        println!("{:.17}", plate_lateral_pressure_stress(row[0], row[1], row[2], row[3]));
    }
}
""")
    subprocess.run([rustc, "--edition", "2024", "-o", binary, harness], check=True)
    actual = subprocess.check_output([binary, *(str(value) for row in rows for value in row[:4])], text=True)
    results = actual.splitlines()
    assert len(results) == len(rows)
    for (coefficient, pressure, span, thickness, expected), output in zip(rows, results):
        oracle, = connection.execute("SELECT ? * ? * POW(? / ?, 2)", (coefficient, pressure, span, thickness)).fetchone()
        assert math.isclose(oracle, expected, rel_tol=1e-12)
        assert math.isclose(float(output), expected, rel_tol=1e-12)
print(f"Production plate stress and SQLite agreed on {len(rows)} pressure cases.")
