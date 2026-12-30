from pathlib import Path
import json
import os
import re
import subprocess
import sys

ticket = Path(__file__).parent
owner = Path(sys.argv[1]) / "⏭️advance-commit-and-codec"
fixture = json.loads((owner / "🧪️tests/🔣️custody.json").read_text())
predicate = re.search(r"^    pub fn commit_ready\(&self\) -> bool \{[\s\S]+?^    }", (owner / "🦀️.rs").read_text(), re.M)[0]
rows = ",".join(
    "(" + f'"{case["id"]}",' + ",".join(str(case[key]).lower() for key in ("complete", "ownsQueue", "slotDelivered", "closing", "ready")) + ")"
    for case in fixture["cases"]
)
source = """
enum ExportStage { Encode, Complete }
struct Slot { delivered: bool }
struct Job {
    stage: ExportStage,
    output_chunks: Option<()>,
    closing: bool,
    slot: Slot,
}
impl Job {
""" + predicate + "\n}\n" + f"""
fn main() {{
    for (name, complete, owns_queue, delivered, closing, ready) in [{rows}] {{
        let job = Job {{
            stage: if complete {{ ExportStage::Complete }} else {{ ExportStage::Encode }},
            output_chunks: owns_queue.then_some(()),
            closing,
            slot: Slot {{ delivered }},
        }};
        assert_eq!(job.commit_ready(), ready, "{{name}}");
    }}
    println!("Passed {len(fixture['cases'])} exact live commit-readiness cases.");
}}
"""
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
binary = generated / ("layout-custody-probe.exe" if os.name == "nt" else "layout-custody-probe")
subprocess.run(["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2024", "-o", str(binary), "-"], input=source, text=True, check=True)
try:
    subprocess.run([str(binary.resolve())], check=True)
finally:
    binary.unlink(missing_ok=True)
