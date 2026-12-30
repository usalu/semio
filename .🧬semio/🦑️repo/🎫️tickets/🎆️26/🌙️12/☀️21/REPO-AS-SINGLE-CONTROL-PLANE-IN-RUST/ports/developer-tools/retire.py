# 🧹️ Removes the TypeScript developer tools once the native tool passed its round. Run from the repository root: python3 -I <this file> [--check].
import pathlib, sys

REPO = "🧰️framework/🛍️products/🦑️repo/🔨️modules"
TOOLS = f"{REPO}/💻️client/🛠️developer-tools"
GONE = [f"{TOOLS}/📜️script.ts", f"{TOOLS}/🟦️.ts", f"{TOOLS}/🏃️process/🟦️.ts", f"{TOOLS}/🧪️tests/🟦️.ts"]
BUDGET = "🧰️framework/🔨️modules/🏃️process/🧪️testing/🎚️budget/🧪️tests/⏳️literal-deadlines/🔣️.json"
ENTRY = '  "🛍️products/🦑️repo/🔨️modules/💻️client/🛠️developer-tools/🧪️tests/🟦️.ts": 4,\n'
dry = "--check" in sys.argv
users = [path for path in pathlib.Path(REPO).rglob("*.ts") if "node_modules" not in path.parts and str(path) not in GONE and ("developer-tools/🟦️" in path.read_text(encoding="utf-8", errors="ignore") or "developer-tools/🏃️process" in path.read_text(encoding="utf-8", errors="ignore"))]
if users and not dry: sys.exit("still imported by: " + ", ".join(map(str, users)))
for name in GONE:
    path = pathlib.Path(name)
    if path.exists():
        print(("would remove " if dry else "removed ") + name)
        if not dry: path.unlink()
folder = pathlib.Path(f"{TOOLS}/🏃️process")
if not dry and folder.is_dir() and not any(folder.iterdir()): folder.rmdir()
text = pathlib.Path(BUDGET).read_text(encoding="utf-8")
if ENTRY in text:
    print(("would change " if dry else "changed ") + BUDGET)
    if not dry: pathlib.Path(BUDGET).write_text(text.replace(ENTRY, ""), encoding="utf-8")
for path in users: print("imports the removed files (wire.py changes it): " + str(path))
import json
FIXTURES, SCHEMA = f"{TOOLS}/🧫️fixtures/🔣️.json", f"{TOOLS}/🧬️schema/🔣️.json"
def rewrite(path, change):
    raw = pathlib.Path(path).read_text(encoding="utf-8")
    data = json.loads(raw)
    change(data)
    text = json.dumps(data, ensure_ascii=False, indent=2) + ("\n" if raw.endswith("\n") else "")
    if text != raw:
        print(("would change " if dry else "changed ") + path)
        if not dry: pathlib.Path(path).write_text(text, encoding="utf-8")
def unused(data):
    for key in ("runtimeCases", "liveProtocols"): data.pop(key, None)
    data["lldbRuntime"].pop("patterns", None)
rewrite(FIXTURES, unused)
rewrite(SCHEMA, lambda data: data["$defs"].pop("LiveProcessPolicy", None))
