"""🔢️ Compile the real Grid count quote against neutral fixtures without building the app."""
import argparse
import json
from pathlib import Path
import os
import re
import subprocess

root = Path.cwd()
ticket = Path(__file__).resolve().parent
grid = root / "✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🔢️grid"
function = re.search(r"pub fn line_behind_exceeds_budget\([\s\S]*?^\}", (grid / "🦀️.rs").read_text(), re.M).group()
cases = json.loads((grid / "🧪️tests/🔬️unit/grid-expansion.json").read_text())
carrier = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🦀️.rs"
leaf = re.search(r"pub const PAGED_TEXT_CARRIER_LEAF_BYTES: usize = [^;]+;", carrier.read_text()).group()
checks = "\n".join(
    f"assert_eq!(line_behind_exceeds_budget([({case['count']}, {case['parts']}, {case['idBytes']}, {case['labelBytes']})]), {str(case['fallback']).lower()});"
    for case in cases
)
source = f"""
mod semio_plugin {{
    const UI_TEXT_MAX_BYTES: usize = 512;
    const UI_FIXED_LIST_ITEMS: usize = 32;
    const UI_DOCUMENT_NODES: usize = 128;
    const TREE_WINDOW_FIXED_NODE_HEADROOM: usize = 24;
    pub const TREE_WINDOW_BODY_NODE_BUDGET: usize = UI_DOCUMENT_NODES - 1 - TREE_WINDOW_FIXED_NODE_HEADROOM;
    {leaf}
}}
{function}
#[test]
fn neutral_grid_cases() {{
    {checks}
}}
"""
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--rustc", type=Path, help="Explicit local compiler when the managed Rust command is unavailable")
args = parser.parse_args()
binary = ticket / "🗑️generated/native-dec10" / ("grid-budget-probe.exe" if os.name == "nt" else "grid-budget-probe")
binary.parent.mkdir(parents=True, exist_ok=True)
compiler = ["repo", "tools", "exec", "--light", "rustc", "--"] if args.rustc is None else [str(args.rustc.resolve(strict=True))]
subprocess.run(
    [*compiler, "--edition=2021", "--test", "--crate-name", "grid_budget_probe", "-o", str(binary), "-"],
    input=source, text=True, check=True,
)
subprocess.run([str(binary)], check=True)
