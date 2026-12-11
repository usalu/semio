import csv
import json
import math
import os
from pathlib import Path
import re
import sqlite3
import subprocess
import sys
import tempfile


fixture, source = map(Path, sys.argv[1:])
with fixture.open(encoding="utf-8", newline="") as stream:
    vectors = list(csv.DictReader(stream, delimiter="\t"))
method = re.search(
    r"(?ms)^    pub fn fan_energy_kwh\(.*?^    }",
    source.read_text(encoding="utf-8"),
).group()
rows = json.dumps(fixture.read_text(encoding="utf-8"), ensure_ascii=False)
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
db = sqlite3.connect(":memory:")
with tempfile.TemporaryDirectory(prefix="din16798-fan-", dir=generated) as work:
    program = Path(work) / "probe.rs"
    binary = Path(work) / "probe.exe"
    program.write_text(method + rf"""
fn main() {{
    for row in {rows}.lines().skip(1) {{
        let [name, sfp, flow, hours, _]: [&str; 5] = row.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let parse = |value: &str| value.parse::<f64>().unwrap();
        match fan_energy_kwh(parse(sfp), parse(flow), parse(hours)) {{
            Some(value) => println!("{{name}}\t{{value}}"),
            None => println!("{{name}}\tunverified"),
        }}
    }}
}}
""", encoding="utf-8")
    subprocess.run([os.environ.get("NORM_WITNESS_RUSTC", "rustc"), "--edition=2024", "-o", binary, program], check=True)
    verdicts = dict(row.split("\t") for row in subprocess.check_output([binary.resolve()], text=True).splitlines())
    for vector in vectors:
        sfp = float(vector["sfp_w_per_m3_s"])
        flow = float(vector["fan_flow_m3_s"])
        hours = float(vector["annual_hours"])
        (watt_hours,) = db.execute(
            "select case when ? >= 0 and ? >= 0 and ? between 0 and 8784 then ? * ? * ? end",
            (sfp, flow, hours, sfp, flow, hours),
        ).fetchone()
        rust = verdicts[vector["case"]]
        expected = vector["kwh"]
        if watt_hours is None or not math.isfinite(watt_hours):
            assert rust == expected == "unverified", vector
        else:
            assert math.isclose(float(rust), watt_hours / 1000, abs_tol=1e-9), vector
            assert math.isclose(float(expected), watt_hours / 1000, abs_tol=1e-9), vector
    print(f"{len(vectors)} fan input cases agree across the production Rust function and SQLite")
