"""Builds T/STAGE-UI: checks out a source file at the content it will have after STAGE-SIGNING and STAGE-OPTIMISE landed (three-way merge of both), and records that content as its base."""
import hashlib, json, pathlib, subprocess, sys, tempfile

ticket = pathlib.Path(__file__).resolve().parent
root = next(p for p in ticket.parents if (p / "Cargo.toml").exists())
stage = ticket / "STAGE-UI"
editor = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/"

def sha(data):
    return hashlib.sha256(data).hexdigest()

def landed(path):
    live = root / path
    current = live.read_bytes() if live.exists() else None
    for name in ("STAGE-SIGNING", "STAGE-OPTIMISE"):
        other = ticket / name
        staged = other / "tree" / path
        if not staged.exists():
            continue
        base = json.loads((other / "stage.json").read_text())["bases"].get(path)
        theirs = staged.read_bytes()
        if current is None or base is None or sha(current) == base:
            current = theirs
            continue
        with tempfile.TemporaryDirectory() as scratch:
            files = [pathlib.Path(scratch) / n for n in ("current", "base", "theirs")]
            for file, data in zip(files, (current, (other / "base" / base).read_bytes(), theirs)):
                file.write_bytes(data)
            merged = subprocess.run(["git", "merge-file", "-p", *map(str, files)], capture_output=True)
            if merged.returncode:
                raise SystemExit(f"conflict {merged.returncode} in {path} with {name}")
            current = merged.stdout
    return current

def checkout(relative):
    path = relative if relative.startswith("✏️s/") or relative.startswith("🧰️") else editor + relative
    index = stage / "stage.json"
    record = json.loads(index.read_text()) if index.exists() else {"version": 1, "id": "STAGE-UI", "lane": "agent", "title": "", "bases": {}, "deletes": []}
    if path in record["bases"]:
        return
    content = landed(path)
    target = stage / "tree" / path
    target.parent.mkdir(parents=True, exist_ok=True)
    if content is None:
        record["bases"][path] = None
    else:
        digest = sha(content)
        (stage / "base").mkdir(parents=True, exist_ok=True)
        (stage / "base" / digest).write_bytes(content)
        target.write_bytes(content)
        record["bases"][path] = digest
    index.write_text(json.dumps(record, indent=1, ensure_ascii=False))

for argument in sys.argv[1:]:
    checkout(argument)
