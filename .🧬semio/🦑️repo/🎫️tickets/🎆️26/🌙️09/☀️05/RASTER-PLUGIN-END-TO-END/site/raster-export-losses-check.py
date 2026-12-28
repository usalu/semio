from pathlib import Path
import json
import os
import sqlite3
import subprocess
import sys
import tempfile

site = Path(__file__).resolve().parent
workspace = Path(sys.argv[1] if len(sys.argv) > 1 else ".").resolve()
losses = workspace / "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/🧾️losses/🦀️.rs"
cases = json.loads((site / "raster-export-losses-fixture.json").read_text(encoding="utf-8"))
query = """
WITH conditions(ordinal, code, applies) AS (
  VALUES (1, 'raster.export.layers-flattened', :layered),
         (2, 'raster.export.guides-dropped', :guides),
         (3, 'raster.export.alpha-dropped',
             :transparent AND :kind IN ('stdio.bmp', 'stdio.jpg', 'stdio.gif')),
         (4, 'raster.export.lossy', :kind = 'stdio.jpg')
)
SELECT code FROM conditions
WHERE :kind != 'stdio.json' AND applies
ORDER BY ordinal
"""
with sqlite3.connect(":memory:") as oracle:
    for case in cases:
        assert [code for (code,) in oracle.execute(query, case)] == case["expected"], case

source = r'''
extern crate self as semio_framework_diagnostic;
extern crate self as semio_s_artifact_raster_raster_model;
use std::io::{self, BufRead};

pub struct Diagnostic {
    pub code: FaultCode, pub severity: Severity, pub span: TextSpan,
    pub message: String, pub expected: Option<()>, pub scope: FaultScope,
}
pub struct FaultCode(String);
impl FaultCode {
    pub fn new(code: impl Into<String>) -> Self { Self(code.into()) }
}
pub enum Severity { Warning }
pub struct TextSpan;
impl TextSpan {
    pub fn at(_: usize, _: usize) -> Self { Self }
}
#[derive(Default)]
pub struct FaultScope;
pub enum RasterLayerNode { Pixel {} }
pub mod snapshot {
    pub struct RasterSnapshot {
        pub layers: Vec<super::RasterLayerNode>, pub guides: Vec<()>,
    }
}

fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let fields: Vec<_> = line.split(' ').collect();
        let layers = vec![RasterLayerNode::Pixel {}];
        let mut snapshot = snapshot::RasterSnapshot { layers, guides: Vec::new() };
        if fields[1] == "1" { snapshot.layers.push(RasterLayerNode::Pixel {}); }
        if fields[2] == "1" { snapshot.guides.push(()); }
        let codes: Vec<_> = losses::raster_export_losses(fields[0], &snapshot, fields[3] == "1")
            .into_iter().map(|diagnostic| diagnostic.code.0).collect();
        println!("LOSS_ROW\t{}", codes.join(" "));
    }
}
'''
generated = site.parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="losses-", dir=generated) as work:
    harness = Path(work) / "check.rs"
    artifact = Path(work) / ("check.exe" if os.name == "nt" else "check")
    harness.write_text(source + "\n#[path = " + json.dumps(losses.as_posix(), ensure_ascii=False) + "]\nmod losses;\n", encoding="utf-8")
    subprocess.run(["repo", "capacity", "run", "--memory=384", "--cpu=1", "--", "repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", str(harness), "-o", str(artifact)], check=True)
    data = "\n".join(f"{row['kind']} {int(row['layered'])} {int(row['guides'])} {int(row['transparent'])}" for row in cases) + "\n"
    child = subprocess.run(["repo", "capacity", "run", "--memory=128", "--", str(artifact)], input=data, text=True, capture_output=True, check=True)
    actual = [line.split("\t", 1)[1].split() for line in child.stdout.splitlines() if line.startswith("LOSS_ROW\t")]
    assert actual == [case["expected"] for case in cases], (actual, child.stdout)
print(f"Verified the Raster export loss implementation against SQLite for {len(cases)} cases.")
