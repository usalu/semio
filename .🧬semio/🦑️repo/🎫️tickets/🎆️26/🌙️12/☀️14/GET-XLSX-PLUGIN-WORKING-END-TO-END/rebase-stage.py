"""🪢️ Carries the files of a stage over to the current live tree: three-way merge on copies, never writes the live tree. Usage: rebase-stage.py <stage> [--write]"""
import hashlib, json, os, subprocess, sys, tempfile

def read(path):
    try:
        with open(path, "rb") as handle:
            return handle.read()
    except OSError:
        return None

def save(path, data):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as handle:
        handle.write(data)

stage, write = sys.argv[1], "--write" in sys.argv
with open(f"{stage}/stage.json", encoding="utf-8") as handle:
    record = json.load(handle)
for folder, _, names in os.walk(f"{stage}/tree"):
    for name in names:
        path = os.path.relpath(os.path.join(folder, name), f"{stage}/tree")
        mine, base, live = read(f"{stage}/tree/{path}"), read(f"{stage}/base/{path}"), read(path)
        if live is None or live == base or live == mine:
            continue
        if base is None:
            print("NOBASE  ", path)
            continue
        with tempfile.TemporaryDirectory() as scratch:
            for label, data in (("mine", mine), ("base", base), ("live", live)):
                save(f"{scratch}/{label}", data)
            result = subprocess.run(["git", "merge-file", "-p", "--diff3", "-L", "stage", "-L", "base", "-L", "live", f"{scratch}/mine", f"{scratch}/base", f"{scratch}/live"], capture_output=True)
        print("CONFLICT" if result.returncode else "MERGED  ", result.returncode, path)
        if write and result.returncode == 0:
            save(f"{stage}/tree/{path}", result.stdout)
            save(f"{stage}/base/{path}", live)
            record["bases"][path] = hashlib.sha256(live).hexdigest()
        elif write:
            save(f"{stage}/conflicts/{path}", result.stdout)
if write:
    with open(f"{stage}/stage.json", "w", encoding="utf-8") as handle:
        json.dump(record, handle, ensure_ascii=False, indent=1)
