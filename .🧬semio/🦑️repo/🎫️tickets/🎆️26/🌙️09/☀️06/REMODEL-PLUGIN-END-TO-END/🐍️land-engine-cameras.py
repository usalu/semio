"""🚚️ Lands ~/.rb/work/engine/new into base and live by three-way merge against ~/.rb/work/engine/origin, registers the capture crate and runs the crate preflight. Usage (repo root): python3 -I <this file> [--check]; writes nothing on any conflict."""
import glob, json, os, pathlib, shutil, subprocess, sys, time

work = pathlib.Path.home() / ".rb/work"
new, origin, base, live = work / "engine/new", work / "engine/origin", work / "base", pathlib.Path.cwd()
ticket = pathlib.Path(__file__).resolve().parent
check = "--check" in sys.argv
stale = "⚙️engine/🏭️reconstruction/📦️packages/🦀️rust/Cargo.toml"

def merged(target, ancestor, wanted):
    if not target.exists() or target.read_bytes() in (wanted.read_bytes(), ancestor.read_bytes() if ancestor.exists() else None):
        return wanted.read_bytes()
    if not ancestor.exists():
        return None
    run = subprocess.run(["git", "merge-file", "-p", str(target), str(ancestor), str(wanted)], capture_output=True)
    return run.stdout if run.returncode == 0 else None

def lock(target, ancestor, wanted):
    def read(path):
        head, *blocks = path.read_text().split("[[package]]\n")
        rows = {}
        for block in blocks:
            lines = block.rstrip("\n").split("\n")
            key = tuple(line for line in lines if line.startswith(("name = ", "version = ", "source = ")))
            start = lines.index("dependencies = [") if "dependencies = [" in lines else len(lines)
            rows[key] = (lines[:start], set(lines[start + 1:lines.index("]", start)]) if start < len(lines) else set())
        return head, rows
    (head, theirs), (_, before), (_, mine) = read(target), read(ancestor), read(wanted)
    for key, (lines, dependencies) in mine.items():
        old = before.get(key, ([], set()))[1]
        if key not in theirs:
            if key not in before:
                theirs[key] = (lines, dependencies)
        else:
            theirs[key] = (theirs[key][0], (theirs[key][1] - (old - dependencies)) | (dependencies - old))
    order = sorted(theirs, key=lambda key: tuple(line.split('"')[1] for line in key))
    block = lambda lines, dependencies: "\n".join(lines + (["dependencies = [", *sorted(dependencies, key=lambda line: line.strip(' ",').split()), "]"] if dependencies else []))
    return (head + "\n".join("[[package]]\n" + block(*theirs[key]) + "\n" for key in order)).encode()

writes, conflicts = [], []
for wanted in sorted(path for path in new.rglob("*") if path.is_file()):
    name = wanted.relative_to(new)
    in_base = merged(base / name, origin / name, wanted)
    in_live = in_base if str(name).endswith(stale) else lock(live / name, origin / name, wanted) if name.name == "Cargo.lock" else merged(live / name, origin / name, wanted)
    for target, data in ((base / name, in_base), (live / name, in_live)):
        if data is None:
            conflicts.append(str(target))
        elif not target.exists() or target.read_bytes() != data:
            writes.append((target, data))

owners = live / "📋️build-owners.json"
text = owners.read_text()
crate = "semio-s-artifact-remodel-remodeling-capture"
if crate not in text:
    engine = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🩺️capture/📦️packages/🦀️rust"
    anchor = text.index('"semio-s-artifact-remodel-remodeling-cmd-view"')
    start = text.rindex("{", 0, anchor)
    indent = text[text.rindex("\n", 0, start) + 1:start]
    row = json.dumps({"name": crate, "root": engine, "manifest": engine + "/Cargo.toml", "packages": []}, ensure_ascii=False, indent=2).replace('"packages": []', '"packages": []').replace("\n", "\n" + indent)
    updated = text[:start] + row + ",\n" + indent + text[start:]
    json.loads(updated)
    writes.append((owners, updated.encode()))

print(f"{len(writes)} writes, {len(conflicts)} conflicts")
for path in conflicts:
    print("CONFLICT", path)
if conflicts or check:
    sys.exit(bool(conflicts))
backup = work / "engine" / time.strftime("backup-%H%M%S")
for target, data in writes:
    if target.exists():
        kept = backup / ("base" if base in target.parents else "live") / target.relative_to(base if base in target.parents else live)
        kept.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(target, kept)
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(data)
failed = []
for tree in ("rm", "pg"):
    if subprocess.run([sys.executable, "-I", str(ticket / "🐍️register-split-crates.py"), str(pathlib.Path.home() / ".rb" / tree)]).returncode:
        failed.append(f"register {tree}")
bun = max(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")), key=os.path.getmtime)
if subprocess.run([bun, str(ticket / "📜️crate-preflight.ts"), str(base)]).returncode:
    failed.append("preflight")
print(f"landed; backup {backup}; failed: {', '.join(failed) or 'none'}")
sys.exit(bool(failed))
