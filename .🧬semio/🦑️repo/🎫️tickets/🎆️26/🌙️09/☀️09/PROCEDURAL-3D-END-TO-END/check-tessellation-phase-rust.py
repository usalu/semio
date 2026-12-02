"""🔬 Compile the exact production status aggregation against the neutral cases."""
import json
from pathlib import Path
import subprocess
import sys

host, old_host, rustc, output = map(Path, sys.argv[1:])
owner = Path("⏱️eval-session/🔭️preview-tessellation-cancellation-and-status/🦀️.rs")
phase_types = (host / "🔭️preview-status/🦀️.rs").read_text()
cases = json.loads((host / "🧪️tests/🧫️fixtures/⏱️cold-preview/📐️phase-precedence.json").read_text())["cases"]


def block(source, marker):
    start = source.index(marker)
    brace = source.index("{", start)
    depth = 1
    for end in range(brace + 1, len(source)):
        depth += (source[end] == "{") - (source[end] == "}")
        if depth == 0:
            return source[start:end + 1]
    raise ValueError(f"Unclosed block: {marker}")


types = ""
for kind, name in [("enum", "PreviewTessellatePhase"), ("struct", "PreviewTessellateProgress"), ("struct", "PreviewTessellateStatus")]:
    types += "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\n" + block(phase_types, f"pub {kind} {name} {{") + "\n"
types += block(phase_types, "impl PreviewTessellatePhase {") + "\n"
test_rows = [
    "(" + "&" + json.dumps(row["phases"]) + ", " + str(int(row.get("pending", False))) + ", " + json.dumps(row["expected"]) + ")"
    for row in cases
]
for label, tree in [("before", old_host), ("after", host)]:
    aggregation = block((tree / owner).read_text(), "pub fn preview_tessellate_status(")
    rust = types + """
use std::collections::BTreeMap;
#[derive(Default)]
struct FixtureSession {
    pending_tessellate_by_hash: Vec<()>,
    preview_diagnostics_by_handle: Vec<()>,
    tessellate_progress_by_hash: Vec<(u64, PreviewTessellateProgress)>,
    preview_tessellate_tolerance: Option<f64>,
    tessellate_handle_by_hash: BTreeMap<u64, String>,
}
fn preview_tessellate_node_hash(_: &str, _: u64) -> u64 {
    panic!("fixtures use no tolerance override");
}
impl FixtureSession {
""" + aggregation + """
}
fn main() {
    let rows: &[(&[&str], usize, &str)] = &[
""" + ",\n".join(test_rows) + """
    ];
    let mut failures = 0;
    for (index, (tags, pending, expected)) in rows.iter().enumerate() {
        let session = FixtureSession {
            pending_tessellate_by_hash: vec![(); *pending],
            tessellate_progress_by_hash: tags.iter().enumerate().map(|(i, tag)| (
                i as u64,
                PreviewTessellateProgress { phase: PreviewTessellatePhase::from_tag(tag), ..Default::default() },
            )).collect(),
            ..Default::default()
        };
        let status = session.preview_tessellate_status();
        let correct = status.phase.tag() == *expected && status.in_flight == *pending as u32;
        println!("{index}: expected {expected}, observed {} ({} pending)", status.phase.tag(), status.in_flight);
        failures += usize::from(!correct);
    }
    std::process::exit(i32::from(failures != 0));
}
"""
    source = output / f"phase-{label}.rs"
    binary = output / f"phase-{label}"
    source.write_text(rust)
    subprocess.run([rustc, "--edition=2024", "-Awarnings", source, "-o", binary], check=True)
    result = subprocess.run([binary], text=True, capture_output=True)
    print(label, result.stdout, sep="\n", end="")
    if result.returncode != (1 if label == "before" else 0):
        raise SystemExit(f"Unexpected {label} result: {result.returncode} {result.stderr}")
