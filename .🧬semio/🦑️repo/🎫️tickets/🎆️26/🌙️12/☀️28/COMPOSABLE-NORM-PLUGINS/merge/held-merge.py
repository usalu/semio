"""🧵 Three-way merges held replica conflicts: held-merge.py [--write] <repo path>…  (base and incoming blobs come from the newest conflict event)"""
import json, os, shutil, subprocess, sys, time
root = "/Users/ueli/Documents/semio"; blobs = "/Volumes/semio-store/v1/blobs"; here = os.path.dirname(os.path.abspath(__file__))
write = "--write" in sys.argv; paths = [p for p in sys.argv[1:] if p != "--write"]
newest = {}
for line in open(f"{root}/.cache/f/conflicts/events.jsonl", encoding="utf-8"):
    event = json.loads(line)
    if event.get("path") in paths: newest[event["path"]] = event
for path in paths:
    event = newest.get(path)
    if not event: print("NO EVENT", path); continue
    blob = lambda digest: f"{blobs}/{digest[:2]}/{digest}"
    merged = subprocess.run(["diff3", "-m", "-L", "local", "-L", "base", "-L", "incoming", f"{root}/{path}", blob(event["base"]), blob(event["sha256"])], capture_output=True)
    count = merged.stdout.count(b"<<<<<<< "); print("conflicts", count, path)
    if count: sys.stdout.write(merged.stdout.decode()[:0]); subprocess.run(["sh", "-c", 'grep -n -A14 "^<<<<<<< " | cut -c1-260 | head -80'], input=merged.stdout)
    if write and not count and merged.returncode == 0:
        name = time.strftime("%d-%H%M%S-") + path.split("/")[-2].replace("/", "_") + "-" + path.split("/")[-1]
        shutil.copy2(f"{root}/{path}", f"{here}/originals/{name}"); open(f"{root}/{path}", "wb").write(merged.stdout)
        open(f"{here}/originals/index.tsv", "a", encoding="utf-8").write(f"{name}\t{path}\n"); print("written")
