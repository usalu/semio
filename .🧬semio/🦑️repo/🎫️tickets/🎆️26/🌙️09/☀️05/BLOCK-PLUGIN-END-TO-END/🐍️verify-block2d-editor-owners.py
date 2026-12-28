"""Check the Block2D editor's two Rust type paths and their Cargo owners."""
import argparse
import json
from pathlib import Path
import tomllib

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("root", type=Path)
parser.add_argument("graph", type=Path)
args = parser.parse_args()
fixture = json.loads(Path(__file__).with_name("🧪️block2d-editor-dependency-owners.json").read_text())
problems = []
for relative, fragments in fixture["sourceIncludes"].items():
    source = (args.root / relative).read_text()
    for fragment in fragments:
        if fragment not in source:
            problems.append(f"{relative} lacks {fragment}")
for relative, old in fixture["rejectedExterns"].items():
    if old in (args.root / relative).read_text():
        problems.append(f"{relative} still uses {old}")

asset = args.root / "✏️s/🔌️plugins/🧱️block/🗿️artifacts/◻️2d"
subset = asset / "🏅️standards/🔖️1/🪆️subsets/✳️any"
editor = tomllib.loads((subset / "✏️editor/📦️packages/🦀️rust/Cargo.toml").read_text())
export = tomllib.loads((subset / "🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml").read_text())
workspace = tomllib.loads((asset / "Cargo.toml").read_text())["workspace"]["dependencies"]
for manifest, package in ((editor, "semio-s-artifact-block-2d-io-write"), (editor, "semio-framework-value"), (export, fixture["typeOwners"]["SemioDrawingFormat"])):
    if manifest["dependencies"].get(package) != {"workspace": True} or package not in workspace:
        problems.append(f"Missing inherited Cargo edge {manifest['package']['name']} -> {package}")

graph = json.loads(args.graph.read_text())["units"]
editor_unit = next(unit for unit in graph if unit["target"]["name"] == "semio_s_artifact_block_2d_editor")
editor_externs = {dependency["extern_crate_name"] for dependency in editor_unit["dependencies"]}
for name in ("semio_s_artifact_block_2d_io_write", "semio_framework_value"):
    if name not in editor_externs:
        problems.append(f"Cargo omitted direct editor extern {name}")
print(json.dumps({"root": str(args.root), "problems": problems}, ensure_ascii=False))
raise SystemExit(bool(problems))
