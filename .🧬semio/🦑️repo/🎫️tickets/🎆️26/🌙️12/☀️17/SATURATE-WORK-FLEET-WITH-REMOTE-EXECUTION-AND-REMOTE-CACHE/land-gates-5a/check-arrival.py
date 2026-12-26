"""🔭️ Read-only: compares the files of landed stages plus extra.json between hub, journals, g1-m07 and g1-m11. Exit 0 when all arrived and none is held.
Usage (from the worktree root): python3 -I <this file> [stage directory]..."""
import concurrent.futures
import hashlib
import json
import os
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).parent
STORE = pathlib.Path(json.load(open(".cache/f/machine.json"))["storeRoot"])
WORKERS = ["g1-m07", "g1-m11"]
STAGES = sys.argv[1:] or [os.path.expanduser("~/.local/share/semio/common-batch-5a1-stage")]

paths = set(json.load(open(HERE / "extra.json")))
for stage in STAGES:
    manifest = json.load(open(os.path.join(stage, "stage.json")))
    paths |= set(manifest["bases"]) | set(manifest.get("deletes", []))
paths = sorted(paths)


def digest(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.isfile(path) else None


def rows(file):
    for line in open(file, errors="replace"):
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if isinstance(row, dict):
            yield row


held = {}
for row in rows(".cache/f/conflicts/events.jsonl"):
    if row["event"] == "conflict-detected":
        held[row["path"]] = row
    elif held.get(row["path"], {}).get("hlc") == row["hlc"]:
        held.pop(row["path"])
open_groups = set()
for row in rows(".cache/f/groups/events.jsonl"):
    if row["event"] == "group-opened":
        open_groups.add(row["group"])
    elif row["event"] in ("group-released", "group-restored"):
        open_groups.discard(row["group"])

wanted = set(paths)
heads = {}
for segment in sorted(STORE.glob("v1/origins/*/segments/*.jsonl")):
    if segment.stat().st_mtime < 1798185000:
        continue
    for event in rows(segment):
        if event.get("path") in wanted and event["hlc"] > heads.get(event["path"], {}).get("hlc", ""):
            heads[event["path"]] = event


def worker(origin):
    found, errors = {}, []
    for start in range(0, len(paths), 40):
        chunk = paths[start:start + 40]
        ran = subprocess.run(["repo", "fleet", "mesh", "call", origin, "read", "--input=" + json.dumps({"paths": chunk}, ensure_ascii=False), "--json", "--language=en"], capture_output=True, text=True, timeout=300)
        try:
            answer = json.JSONDecoder().raw_decode(ran.stdout.lstrip())[0]
            found.update({row["path"]: row.get("sha256") for row in answer["result"]["rows"]})
        except (ValueError, KeyError, TypeError):
            errors.append(f"{origin}: chunk {start} unanswered (exit {ran.returncode}) {(ran.stdout or ran.stderr)[:200]}")
        print(f"{origin}: {min(start + 40, len(paths))}/{len(paths)}", file=sys.stderr, flush=True)
    return origin, found, errors


with concurrent.futures.ThreadPoolExecutor(len(WORKERS)) as pool:
    answers = list(pool.map(worker, WORKERS))

bad = 0
for path in paths:
    hub = digest(path)
    faults = []
    row = held.get(path)
    if row and row.get("held"):
        faults.append("held " + ("orphan " if row["hlc"] not in open_groups else "open ") + row["hlc"])
    head = heads.get(path)
    sent = None if head is None or head["operation"] == "delete" else head.get("sha256")
    missing = [origin + " differs" for origin, found, _ in answers if found.get(path) != hub]
    if missing and head is not None and sent != hub:
        faults.append("journal head differs")
    faults += missing
    if faults:
        bad += 1
        print(", ".join(faults), "|", path)
errors = [error for _, _, each in answers for error in each]
for error in errors:
    print(error)
print(f"{len(paths)} paths, {bad} with a fault, {len([p for p in paths if p not in heads])} without a journal event since 25 Dec (normal for files already equal to the fleet head)")
sys.exit(1 if bad or errors else 0)
