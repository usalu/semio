"""🔬️ Measurement only: mounts count.rs and the cut pairs into the note unit tests. python3 install.py --root <tree>"""
import pathlib, shutil, sys

here = pathlib.Path(__file__).resolve().parent
root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1]).resolve()
assert root.name != "final-src", "measurement only"
unit = root / "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit"
folder = unit / "⏱️replay-count"
folder.mkdir(exist_ok=True)
shutil.copyfile(here / "count.rs", folder / "🦀️.rs")
shutil.copytree(here / "pairs", folder / "pairs", dirs_exist_ok=True)
tests = unit / "🦀️.rs"
mount = '#[cfg(test)]\n#[path = "⏱️replay-count/🦀️.rs"]\nmod replay_count;\n'
text = tests.read_text()
if "mod replay_count;" not in text:
    tests.write_text(text + mount)
manifest = unit / "📦️packages/🦀️rust/Cargo.toml"
cargo = manifest.read_text()
if "semio-framework-job" not in cargo:
    manifest.write_text(cargo.replace("[dependencies]\n", '[dependencies]\nsemio-framework-job = { workspace = true, features = ["testkit"] }\nsemio-framework-value = { path = "../../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📦️packages/🦀️rust" }\n'))
print("installed")
