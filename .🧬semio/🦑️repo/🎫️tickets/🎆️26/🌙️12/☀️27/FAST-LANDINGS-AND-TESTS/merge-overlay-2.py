"""🧵️ Builds one stage from overlay-speed-2, overlay-packages and slot-retire on top of 5a8-1 and round-record-2-5a8: per file the last stage that writes it, three-way merged when the content it was built on differs from the content of the lower layers, then the additions of overlay-2-additions-stage, each of which must be built on exactly that content. Writes only the target stage; the single stages stay. Usage: python3 -I merge-overlay-2.py <checkout> [<target stage>]"""
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile

HOME = os.path.expanduser("~/.local/share/semio/")
ROOT = sys.argv[1]
TARGET = HOME + (sys.argv[2] if len(sys.argv) > 2 else "overlay-2-stage")
PARTS = ["overlay-speed-2-stage", "overlay-packages-stage", "slot-retire-stage"]
LOWER = ["round-record-2-5a8-stage", "5a8-1-stage"]
ADDITIONS = "overlay-2-additions-stage"

read = lambda path: open(path, "rb").read()
sha = lambda data: hashlib.sha256(data).hexdigest()
stage = lambda name: json.load(open(HOME + name + "/stage.json", encoding="utf-8"))
short = lambda path: path.split("🚉️land/")[-1]


def lower(path):
    for name in LOWER:
        if os.path.isfile(HOME + name + "/tree/" + path):
            return read(HOME + name + "/tree/" + path), name
    if os.path.isfile(ROOT + "/" + path):
        return read(ROOT + "/" + path), "live"
    return None, "new"


writers = {}
for part in PARTS:
    for path in stage(part)["bases"]:
        writers.setdefault(path, []).append(part)
bases, rows, conflicts = {}, [], []
os.makedirs(TARGET + "/base", exist_ok=True)
shutil.rmtree(TARGET + "/tree", ignore_errors=True)
for path, parts in sorted(writers.items()):
    for earlier, later in zip(parts, parts[1:]):
        built_on = stage(later)["bases"][path]
        theirs = sha(read(HOME + earlier + "/tree/" + path))
        if built_on != theirs:
            sys.exit(short(path) + ": " + later + " was not built on " + earlier)
    final = read(HOME + parts[-1] + "/tree/" + path)
    was = stage(parts[0])["bases"][path]
    now, layer = lower(path)
    how = "taken from " + parts[-1] + (" (it contains " + ", ".join(parts[:-1]) + ")" if len(parts) > 1 else "")
    if was is None and now is not None and now != final:
        sys.exit(short(path) + ": new in " + parts[0] + " but present in " + layer)
    if was is not None and (now is None or sha(now) != was):
        old = HOME + parts[0] + "/base/" + was
        if now is None or not os.path.isfile(old):
            sys.exit(short(path) + ": no content for a three-way merge")
        with tempfile.TemporaryDirectory() as work:
            ours, basis, other = (work + "/" + name for name in ("ours", "basis", "theirs"))
            for target, data in ((ours, final), (basis, read(old)), (other, now)):
                open(target, "wb").write(data)
            merged = subprocess.run(["git", "merge-file", "-p", ours, basis, other], capture_output=True)
        if merged.returncode != 0:
            conflicts.append(short(path))
        final = merged.stdout
        how += ", three-way with " + layer
    os.makedirs(os.path.dirname(TARGET + "/tree/" + path), exist_ok=True)
    open(TARGET + "/tree/" + path, "wb").write(final)
    bases[path] = None if now is None else sha(now)
    if now is not None:
        open(TARGET + "/base/" + bases[path], "wb").write(now)
    rows.append((short(path), how, layer))
for path, built_on in sorted(stage(ADDITIONS)["bases"].items()):
    current = read(TARGET + "/tree/" + path) if os.path.isfile(TARGET + "/tree/" + path) else lower(path)[0]
    if (None if current is None else sha(current)) != built_on:
        sys.exit(short(path) + ": " + ADDITIONS + " was built on other content")
    now, layer = lower(path)
    os.makedirs(os.path.dirname(TARGET + "/tree/" + path), exist_ok=True)
    shutil.copyfile(HOME + ADDITIONS + "/tree/" + path, TARGET + "/tree/" + path)
    bases[path] = None if now is None else sha(now)
    if now is not None:
        open(TARGET + "/base/" + bases[path], "wb").write(now)
    rows.append((short(path), "then " + ADDITIONS, layer))
for name in os.listdir(TARGET + "/base"):
    if name not in bases.values():
        os.remove(TARGET + "/base/" + name)
json.dump({"version": 1, "id": os.path.basename(TARGET), "lane": "agent", "title": "Overlay: package folder lists, clone instead of walk, workspace links into the overlay, slot retirement, walk reasons, member link law", "after": ["round-record-2-5a8-stage"], "bases": bases, "deletes": []}, open(TARGET + "/stage.json", "w", encoding="utf-8"), ensure_ascii=False, indent=1)
for row in rows:
    print("%-55s %-9s %s" % (row[0], row[2], row[1]))
print("files", len(rows), "conflicts", conflicts)
sys.exit(1 if conflicts else 0)
