"""🧪 Compare the language-independent coupon witness against SQLite."""

import csv
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
root = next(parent.parent for parent in ticket.parents if parent.name == ".🧬semio")
fixture = next(root.glob("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🌬️part-7/🧪️material/🧪️cases.tsv"))
source = fixture.with_name("🦀️.rs").read_text(encoding="utf-8")
function = source[source.index("fn material_permeability("):].split("\n}\n", 1)[0] + "\n}\n"
trace = fixture.parents[5] / "🧭️spec-trace/🔣️.json"
doc = json.loads(trace.read_text(encoding="utf-8"))
assert any(row["id"] == "D-41" and row["realisation"].get("entry") == "DINL-03" for row in doc["items"])
assert 'pub(crate) const ENTRY: &str = "DINL-03"' in source and 'en: "Measured airtight-layer material"' in source
assert 'status(if passes { CheckStatus::Info } else { CheckStatus::Warning })' in source
assert len(source.splitlines()) < 4000
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    rust = Path(scratch) / "coupon.rs"
    binary = Path(scratch) / "coupon"
    rust.write_text(function + r'''
use std::io::{self, BufRead};
fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let f: Vec<f64> = line.split('\t').map(|s| s.parse().unwrap()).collect();
        println!("{}", match material_permeability("sample/report", f[2], f[0], f[1]) { None => "unverified", Some((_, true)) => "pass", Some((_, false)) => "fail" });
    }
}
''', encoding="utf-8")
    subprocess.run([os.environ.get("SEMIO_COUPON_RUSTC", "rustc"), "--edition", "2024", str(rust), "-o", str(binary)], check=True, cwd=root)
    with fixture.open(encoding="utf-8", newline="") as source_file:
        witness = list(csv.DictReader(source_file, delimiter="\t"))
    actual = subprocess.check_output([binary], text=True, input="".join("\t".join(row[key] for key in ("flow_m3_h", "area_m2", "pressure_pa")) + "\n" for row in witness)).splitlines()
    assert actual == [row["result"] for row in witness]
with fixture.open(encoding="utf-8", newline="") as source, sqlite3.connect(":memory:") as db:
    rows = list(csv.DictReader(source, delimiter="\t"))
    for row in rows:
        value = db.execute("SELECT CASE WHEN ? != 50 OR ? < 0 OR ? <= 0 THEN 'unverified' WHEN ? / ? <= 0.10000000000000002 THEN 'pass' ELSE 'fail' END", (float(row["pressure_pa"]), float(row["flow_m3_h"]), float(row["area_m2"]), float(row["flow_m3_h"]), float(row["area_m2"]))).fetchone()[0]
        assert value == row["result"], row
print(f"SQLite matched {len(rows)} material coupon cases")
