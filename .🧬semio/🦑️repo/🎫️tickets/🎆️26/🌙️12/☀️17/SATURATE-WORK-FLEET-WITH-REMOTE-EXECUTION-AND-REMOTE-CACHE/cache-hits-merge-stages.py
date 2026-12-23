"""🧺️ Builds one `repo land` changeset from several stages, three-way merging every file against the base its own stage was made from, onto the live file; any conflict or unreadable base refuses and leaves nothing behind. Run from the checkout root: python3 -I <this file> <new-stage> <stage>..."""
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile

target, stages = sys.argv[1], sys.argv[2:]
if os.path.exists(target):
    sys.exit(f"{target} exists")


def digest(data):
    return None if data is None else hashlib.sha256(data).hexdigest()


def read(path):
    if not os.path.exists(path):
        return None
    with open(path, "rb") as handle:
        return handle.read()


def merge(path, current, base, theirs):
    if current == base:
        return theirs
    if theirs == base or current == theirs:
        return current
    if None in (current, base, theirs):
        sys.exit(f"one side creates or removes what another changes: {path}")
    with tempfile.TemporaryDirectory() as folder:
        names = []
        for name, data in (("current", current), ("base", base), ("theirs", theirs)):
            names.append(os.path.join(folder, name))
            with open(names[-1], "wb") as handle:
                handle.write(data)
        run = subprocess.run(["git", "merge-file", "-p", *names], capture_output=True)
    if run.returncode:
        sys.exit(f"conflict: {path}")
    return run.stdout


live, merged, deletes = {}, {}, set()
for stage in stages:
    with open(os.path.join(stage, "stage.json"), encoding="utf-8") as handle:
        manifest = json.load(handle)
    removed = set(manifest.get("deletes", []))
    written = {os.path.relpath(os.path.join(folder, name), os.path.join(stage, "tree")) for folder, _, names in os.walk(os.path.join(stage, "tree")) for name in names if name != ".DS_Store"}
    for path in sorted(written | removed):
        recorded = manifest["bases"].get(path)
        base = None
        if recorded is not None:
            base = read(os.path.join(stage, "base", path))
            if digest(base) != recorded:
                base = read(os.path.join(stage, "base", recorded))
            if digest(base) != recorded:
                sys.exit(f"{stage}: no base copy for {path}")
        if path not in merged:
            live[path] = merged[path] = read(path)
        theirs = None if path in removed else read(os.path.join(stage, "tree", path))
        before = merged[path]
        merged[path] = merge(path, before, base, theirs)
        if digest(before) != recorded:
            print("merged", os.path.basename(os.path.normpath(stage)), path.split("📚️library/")[-1])
        if path in removed:
            deletes.add(path)

name = os.path.basename(os.path.normpath(target))
bases = {}
for path, data in merged.items():
    if data == live[path]:
        continue
    bases[path] = digest(live[path])
    for half, content in (("base", live[path]), ("tree", data)):
        if content is not None:
            destination = os.path.join(target, half, path)
            os.makedirs(os.path.dirname(destination), exist_ok=True)
            with open(destination, "wb") as handle:
                handle.write(content)
os.makedirs(os.path.join(target, "tree"), exist_ok=True)
with open(os.path.join(target, "stage.json"), "w", encoding="utf-8") as handle:
    json.dump({"version": 1, "id": name, "lane": "fleet-cache-hits", "title": name, "bases": bases, "deletes": sorted(deletes & set(bases))}, handle, ensure_ascii=False, indent=2)
print(len(bases), "files from", len(stages), "stages")
