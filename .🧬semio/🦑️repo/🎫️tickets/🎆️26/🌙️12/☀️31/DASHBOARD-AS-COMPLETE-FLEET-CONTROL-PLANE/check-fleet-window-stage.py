"""🩺️ Reads the fleet window stage against live without compiling: bases, include and module paths, words of the agent sessions, Cargo paths, labels, row actions and the protocol revision."""
import hashlib, json, os, pathlib, re, sys

LIVE = pathlib.Path(__file__).resolve().parents[7]
STAGE = pathlib.Path(os.path.expanduser("~/.local/share/semio/fleet-window-reads-the-records-stage"))
DASHBOARD = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/"
FORBIDDEN = r"agent_runtime|agent-runtime|SessionsMachine|SessionsWatch|SessionsCommand|SessionsOutcome|SeenSession|MachineLink|RemotePresence|RemoteView|remote::|levels::|level_lines|herdr|🛰️sessions|🎮️remote|🪜️levels"

manifest = json.loads((STAGE / "stage.json").read_text("utf-8"))
tree = STAGE / "tree"
texts = {path: (tree / path).read_text("utf-8") for path in manifest["bases"]}
problems = []
digest = lambda data: hashlib.sha256(data).hexdigest()
read = lambda path: texts[path] if path in texts else (LIVE / path).read_text("utf-8")
exists = lambda path: path in texts or (LIVE / path).exists()

for path in tree.rglob("*"):
    if path.is_file() and path.relative_to(tree).as_posix() not in manifest["bases"]:
        problems.append(f"not listed: {path.relative_to(tree)}")
for path, base in manifest["bases"].items():
    live = LIVE / path
    if base is None:
        if live.exists(): problems.append(f"declared new but live: {path}")
    elif not live.exists() or digest(live.read_bytes()) != base:
        problems.append(f"base differs from live: {path}")
    elif digest((STAGE / "base" / base).read_bytes()) != base:
        problems.append(f"base copy broken: {path}")
    if len(str(LIVE / path)) > 256: problems.append(f"path too long: {path}")
    if path.endswith(".json"):
        try: json.loads(texts[path])
        except ValueError as error: problems.append(f"not JSON: {path}: {error}")

targets = 0
for path, text in texts.items():
    folder = os.path.dirname(path)
    if path.endswith(".rs"):
        for target in re.findall(r'(?:include_str!\(\s*|include!\(\s*|#\[path\s*=\s*)"([^"]+)"', text):
            targets += 1
            found = os.path.normpath(os.path.join(folder, target))
            if not exists(found): problems.append(f"missing target: {path} -> {target}")
    if path.endswith("Cargo.toml") and path != "Cargo.toml":
        for target in re.findall(r'\bpath\s*=\s*"([^"]+)"', text):
            found = os.path.normpath(os.path.join(folder, target))
            if target.endswith(".rs"):
                if not exists(found): problems.append(f"missing Cargo source: {path} -> {target}")
            elif not exists(os.path.join(found, "Cargo.toml")):
                problems.append(f"missing Cargo path: {path} -> {target}")
for member in re.findall(r'"([^"]*🩻️fleet-facts[^"]*)"', texts["Cargo.toml"]):
    if not exists(member + "/Cargo.toml"): problems.append(f"missing member: {member}")

for path, text in texts.items():
    before = set((LIVE / path).read_text("utf-8").splitlines()) if manifest["bases"][path] else set()
    for number, line in enumerate(text.splitlines(), 1):
        if line not in before and re.search(FORBIDDEN, line): problems.append(f"session word: {path}:{number}: {line.strip()[:120]}")

labels = DASHBOARD + "🖥️terminal/🌐️labels/🦀️.rs"
entry = r'^    (\w+): "((?:[^"\\]|\\.)*)", "((?:[^"\\]|\\.)*)";'
now = {name: (english, german) for name, english, german in re.findall(entry, texts[labels], re.M)}
added = set(now) - {row[0] for row in re.findall(entry, read(labels) if labels not in texts else (LIVE / labels).read_text("utf-8"), re.M)}
code = "\n".join(text for path, text in texts.items() if path.endswith(".rs"))
for name in sorted(added):
    if not all(now[name]): problems.append(f"label without both languages: {name}")
    if not re.search(rf"\.{name}\b", code): problems.append(f"new label unused: {name}")
for path, text in texts.items():
    if not path.endswith(".rs"): continue
    for name in re.findall(r"\b(?:text|frame\.text|self\.text\(\))\.((?:fleet|action)_\w+)", text):
        if name not in now: problems.append(f"unknown label: {path}: {name}")

panes = DASHBOARD + "🖥️terminal/📋️panes/🦀️.rs"
enum = re.search(r"pub enum RowAction \{(.*?)\}\n", texts[panes]).group(1)
variants = set(re.findall(r"(?:^|, )\s*([A-Z]\w*)", enum))
for path, text in texts.items():
    for name in re.findall(r"\bRowAction::(\w+)", text):
        if name not in variants: problems.append(f"unknown row action: {path}: {name}")

revision = lambda text: int(re.search(r"pub const PROTOCOL: u32 = (\d+);", text).group(1))
ipc = DASHBOARD + "🌀️daemon/✉️ipc/🦀️.rs"
wanted = revision(texts[ipc])
if wanted != revision((LIVE / ipc).read_text("utf-8")) + 1: problems.append("protocol is not one above live")
fixture = DASHBOARD + "🧪️tests/🧫️fixtures/🌀️control-plane/🔣️.json"
if set(map(int, re.findall(r'"protocol":\s*(\d+)', texts[fixture]))) != {wanted}: problems.append("fixture protocol differs")
if f"protocol revision {wanted}." not in texts[DASHBOARD + "🧬️schema/🌀️daemon/🔣️.json"]: problems.append("schema protocol differs")

keymap = json.loads(texts[DASHBOARD + "⚙️preferences/⌨️keymap/🔣️.json"])
for row in (row for value in keymap.values() if isinstance(value, list) for row in value if isinstance(row, dict)):
    if str(row.get("action", "")).startswith("fleet-") and f'"{row["action"]}" =>' not in texts[labels]: problems.append(f"action without label arm: {row['action']}")

new = sum(base is None for base in manifest["bases"].values())
print(f"files {len(texts)} (new {new}, changed {len(texts) - new}), include/path targets {targets}, new labels {len(added)}, protocol {wanted}")
for problem in problems: print(problem)
print("OK" if not problems else f"FAIL {len(problems)}")
sys.exit(1 if problems else 0)
