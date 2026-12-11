"""🎚️ Compile the curation count functions against the shared neutral cases."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--rustc", type=Path, help="Explicit local compiler when the managed Rust command is unavailable")
args = parser.parse_args()
subset = Path("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any")
domain = (subset / "🧬️schema/🧾️domain/🦀️.rs").read_text()
cases = json.loads((subset / "🧪️tests/🧫️fixtures/curation-delta.json").read_text())
names = ("curated_count", "curation_delta", "curation_decision_for_delta", "curation_decision_for_set", "apply_curation_decision")
functions = "\n".join(re.search(rf"(?:pub )?fn {name}\([\s\S]*?^\}}", domain, re.M).group() for name in names)
decision = re.search(r"#\[derive\(Clone, Debug, PartialEq\)\]\npub enum CurationDecision \{[\s\S]*?^\}", domain, re.M).group()
checks = ", ".join(f"({case['initial']}_u32, {case['delta']}_i64, {case['expected']}_u32)" for case in cases)
source = f"""
#[derive(Clone, Debug, PartialEq)] pub struct CuratedItem {{ object_id: String, count: u32 }}
struct Stock {{ id: String, availability: u32 }}
pub struct CurationSnapshot {{ curated: Vec<CuratedItem>, stock_extra: Vec<Stock> }}
{decision}
{functions}
#[test]
fn neutral_delta_cases() {{
    for (count, delta, expected) in [{checks}] {{
        let mut document = CurationSnapshot {{
            curated: vec![CuratedItem {{object_id: "part".into(), count}}],
            stock_extra: vec![Stock {{id: "part".into(), availability: 8}}],
        }};
        curation_delta(&mut document, "part", delta);
        assert_eq!(curated_count(&document, "part"), expected);
    }}
}}
"""
generated = Path(__file__).resolve().parent / "🗑️generated/native-dec10"
generated.mkdir(parents=True, exist_ok=True)
binary = generated / ("curation-delta-probe.exe" if os.name == "nt" else "curation-delta-probe")
command = ["repo", "tools", "exec", "--light", "rustc", "--"] if args.rustc is None else [str(args.rustc.resolve(strict=True))]
subprocess.run([*command, "--edition=2021", "--test", "--crate-name", "curation_delta_probe", "-o", str(binary), "-"], input=source, text=True, check=True)
subprocess.run([str(binary)], check=True)
