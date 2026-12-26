"""🪟️ Installs the window-load law into a tree: test files, one include and one test dependency. python3 apply.py --root <tree> [--check]."""
import pathlib, shutil, subprocess, sys

here = pathlib.Path(__file__).resolve().parent
root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1]).resolve()
store = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store"
tests = store / "🧪️tests/🧪️supersede-replay"
folder = tests / "🪟️window-load"
index, manifest = tests / "🦀️.rs", store / "🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust/Cargo.toml"
include = 'include!("🪟️window-load/🦀️.rs");\n'
anchor = 'include!("📇️history-head/🦀️.rs");\n'
dependency = 'semio-os-store-initialization-replay = { path = "../../../../../🏗️initialization/🔁️replay/📦️packages/🦀️rust" }\n'
after = 'semio-os-store-initialization-runtime = { path'
text, cargo = index.read_text(), manifest.read_text()
assert anchor in text and after in cargo, "anchors"
if "--check" in sys.argv:
    print("anchors hold")
    sys.exit()
folder.mkdir(exist_ok=True)
shutil.copyfile(here / "law.rs", folder / "🦀️.rs")
subprocess.run([sys.executable, str(here / "oracle.py"), str(folder / "🔣️.json")], check=True)
if include not in text:
    index.write_text(text.replace(anchor, anchor + include))
if "semio-os-store-initialization-replay" not in cargo:
    manifest.write_text(cargo.replace(after, dependency + after))
print("installed")
