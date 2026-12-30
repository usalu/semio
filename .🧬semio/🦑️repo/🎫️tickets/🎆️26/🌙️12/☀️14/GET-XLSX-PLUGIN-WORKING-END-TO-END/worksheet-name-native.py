"""📏️ Exercises the live worksheet-name function with the neutral lifecycle fixture."""

import json
import pathlib
import subprocess
import sys
import tempfile

ticket = pathlib.Path(__file__).parent
owner = pathlib.Path(sys.argv[1])
fixture = json.loads((owner / "🧪️tests/🧫️fixtures/🔁️lifecycle.json").read_text())
source = (owner / "🔁️lifecycle.rs").read_text()
function = source[source.index("pub fn default_name"):]
stems = {"en": "Sheet", "de": "Tabelle"}
cases = []
for case in fixture["plans"] + fixture["defaultNames"]:
    stem = stems[case["locale"]]
    names = case.get("sheets")
    if names is None:
        start, count = (case["series"][field] for field in ("start", "count"))
        names = [f"{stem.upper()}{n}" for n in range(start, start + count)]
    expected = case.get("expected", case.get("addName"))
    cases.append("\t".join((stem, expected, *names)))
runner = r"""
use std::{io::{self, BufRead}, time::Instant};

fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let mut fields = line.split('\t');
        let stem = fields.next().unwrap();
        let expected = fields.next().unwrap();
        let index: Vec<_> = fields.map(|name| (String::new(), name.to_string())).collect();
        assert_eq!(default_name(&index, stem), expected);
    }
    for count in [1024_usize, 4096] {
        let index: Vec<_> = (count + 1..=count * 2)
            .map(|number| (String::new(), format!("SHEET{number}")))
            .collect();
        let start = Instant::now();
        assert_eq!(default_name(&index, "Sheet"), format!("Sheet{}", count * 2 + 1));
        println!("{count} occupied candidates: {:.3}ms", start.elapsed().as_secs_f64() * 1000.0);
    }
}
"""
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    path = pathlib.Path(scratch) / "probe.rs"
    path.write_text(function + runner)
    binary = pathlib.Path(scratch) / "probe"
    subprocess.run([rustc, "--edition=2021", "-O", str(path), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], input="\n".join(cases) + "\n", text=True, check=True)
print(f"Native source: {len(cases)} fixture cases passed")
