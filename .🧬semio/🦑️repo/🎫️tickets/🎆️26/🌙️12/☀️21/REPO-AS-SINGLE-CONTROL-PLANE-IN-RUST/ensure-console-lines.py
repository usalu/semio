"""🩹️ Verifies the console crate lines in the shared manifests and restores the ones an inbound replica write removed."""
import pathlib
ROOT = pathlib.Path.cwd()
MODULES = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
PREFIX = MODULES + "🎛️dashboard/🎛️console/"
FOLDERS = ["🖥️host", "🗂️projects", "📡️fleet", "🧠️kernel", "🌐️web", "🪟️view", "⌨️terminal", "🧠️kernel/🛂️gateway", "🛂️gateway"]
manifest = ROOT / "Cargo.toml"
text = manifest.read_text()
anchor = f'    "{MODULES}🎛️dashboard/📊️fleet/📦️packages/🦀️rust",\n'
assert text.count(anchor) == 1
missing = [f'    "{PREFIX}{folder}/📦️packages/🦀️rust",\n' for folder in FOLDERS if (ROOT / PREFIX / folder / "📦️packages/🦀️rust/Cargo.toml").exists()]
missing = [line for line in missing if line not in text]
if missing:
    manifest.write_text(text.replace(anchor, "".join(missing) + anchor))
print("members restored:", len(missing))
dashboard = (ROOT / MODULES / "🎛️dashboard/📦️packages/🦀️rust/Cargo.toml").read_text()
print("dashboard console dependencies:", sum(line.startswith("console_") for line in dashboard.splitlines()))
print("dashboard wiring:", "mod console;" in (ROOT / MODULES / "🎛️dashboard/🦀️.rs").read_text())
print("build owner rows:", (ROOT / "📋️build-owners.json").read_text().count('"name": "@semio-tech/repo-dashboard-console-'))
