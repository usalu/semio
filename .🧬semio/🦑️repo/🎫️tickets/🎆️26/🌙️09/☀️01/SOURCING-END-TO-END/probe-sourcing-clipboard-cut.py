"""Compile the exact Sourcing cut implementation and check the neutral vectors."""
import json
from pathlib import Path
import subprocess

ticket = Path(__file__).parent
editor = Path("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️clipboard")
source = (editor / "🦀️.rs").read_text()
start = source.index("pub fn cut(")
end = source.index("\n}", start) + 2
fixture = json.loads((editor / "🧪️tests/🔬️unit/cut-selection.json").read_text())
out = ticket / "🗑️generated" / "native-dec10"
out.mkdir(parents=True, exist_ok=True)
program = out / "clipboard-cut.rs"
binary = out / "clipboard-cut"
assertions = []
for case in fixture:
    selected = json.dumps(case["selected"])
    expected = json.dumps(case["expected"])
    assertions.append(f"assert_eq!(cut(&document, &{selected}.map(str::to_string)), Vec::<String>::from({expected}.map(str::to_string)));")
program.write_text(
    """
struct StockKind { id: String }
struct CuratedItem { object_id: String }
struct CurationSnapshot { stock_extra: Vec<StockKind>, curated: Vec<CuratedItem> }
type SourcingMutation = String;
fn delete_curated_item(id: String) -> SourcingMutation { id }
""" + source[start:end] + """
fn main() {
    let document = CurationSnapshot {
        stock_extra: ["beam-kvh-c24", "beam-steel-hea160", "beam-steel-ipe200"].into_iter().map(|id| StockKind { id: id.into() }).collect(),
        curated: ["beam-kvh-c24", "beam-steel-hea160", "unstocked-curated"].into_iter().map(|object_id| CuratedItem { object_id: object_id.into() }).collect(),
    };
""" + "\n".join(assertions) + "\n}\n"
)
rustc = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
subprocess.run([rustc, "--edition=2021", "-o", binary, program], check=True)
subprocess.run([binary.resolve()], check=True)
print(f"Extracted production Rust cut: {len(fixture)} vectors passed")
