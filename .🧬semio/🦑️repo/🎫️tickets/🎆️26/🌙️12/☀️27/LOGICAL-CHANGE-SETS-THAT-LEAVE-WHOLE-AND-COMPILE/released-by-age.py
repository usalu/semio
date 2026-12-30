"""released-by-age.py: which held saves the hub applied by itself after six hours, what they took from the text that stood there, and what of it is still missing on live. Clean repairs (live plus the change of the replaced text) become a stage. Nothing goes live.

usage: python3 -I released-by-age.py <days> <stage name>
"""
import collections
import glob
import hashlib
import json
import os
import subprocess
import sys
import tempfile
import time

os.chdir("/Users/ueli/Documents/semio")
STORE, HOME, now = "/Users/Shared/semio-store/v1/", os.path.expanduser("~/.local/share/semio/"), time.time()
since, stage = now - float(sys.argv[1]) * 86400, HOME + sys.argv[2]


def content(sha):
    try:
        return open(f"{STORE}blobs/{sha[:2]}/{sha}", encoding="utf8").read().split("\n")
    except (OSError, UnicodeDecodeError, TypeError):
        return None


rows, reasons = {}, collections.Counter()
for line in open(".cache/f/held-stale.jsonl", encoding="utf8"):
    if '"path"' not in line:
        continue
    row = json.loads(line)
    if not row.get("hlc") or not row.get("sha256") or int(row["hlc"][:13]) / 1000 < since:
        continue
    reasons[row.get("reason")] += 1
    if row.get("reason") == "stale-writer":
        rows[row["path"], row["hlc"]] = row
wanted, later = {path for path, _ in rows}, collections.defaultdict(list)
for file in glob.glob(STORE + "origins/*/segments/*.jsonl"):
    if os.path.getmtime(file) < since:
        continue
    for line in open(file, encoding="utf8", errors="replace"):
        event = json.loads(line)
        if event.get("path") in wanted and event.get("operation") in ("put", "delete"):
            later[event["path"]].append(event["hlc"])
print("held in the window:", dict(reasons), "| stale-writer saves:", len(rows))
count, bases = collections.Counter(), {}
for (path, clock), row in sorted(rows.items(), key=lambda item: item[0][1]):
    due = int(clock[:13]) / 1000 + 21600
    if due > now:
        count["still held or settled before"] += 1
        continue
    if any(other > clock and int(other[:13]) / 1000 < due + 90 for other in later[path]):
        count["something newer came in time"] += 1
        continue
    count["applied by age"] += 1
    base, head, save = content(row.get("base")), content(row.get("head")), content(row["sha256"])
    if None in (base, head, save):
        count["  content gone or no text"] += 1
        continue
    taken = [line for line in head if line.strip() and line not in set(base) and line not in set(save)]
    back = [line for line in base if line.strip() and line not in set(head) and line in set(save)]
    if not taken and not back:
        count["  took nothing away"] += 1
        continue
    count["  took the change of another"] += 1
    note = f"{time.strftime('%d %H:%M', time.localtime(due))} {clock[21:]} save {row['sha256'][:8]} over {row['head'][:8]}, base {row['base'][:8]}: {len(taken)} lines gone, {len(back)} old lines back"
    if not os.path.exists(path):
        print(note, "| file is gone from live |", path)
        continue
    live = open(path, encoding="utf8").read().split("\n")
    missing = [line for line in taken if line not in set(live)]
    if not missing and not [line for line in back if line in set(live)]:
        count["  repaired since"] += 1
        continue
    names = [f"{STORE}blobs/{row[key][:2]}/{row[key]}" for key in ("base", "head")]
    done = subprocess.run(["git", "merge-file", "-p", path, *names], stdout=subprocess.PIPE)
    clean = done.returncode == 0 and done.stdout != open(path, "rb").read()
    count["  STILL MISSING on live"] += 1
    print(note, f"| still missing {len(missing)} | {'CLEAN repair' if clean else 'conflicts ' + str(done.returncode)} | {path}")
    target = f"{stage}{'' if clean else '-conflicts'}/tree/{path}"
    os.makedirs(os.path.dirname(target), exist_ok=True)
    open(target, "wb").write(done.stdout)
    if clean:
        bases[path] = hashlib.sha256(open(path, "rb").read()).hexdigest()
if bases:
    json.dump({"version": 1, "id": sys.argv[2], "lane": "agent", "title": "Changes that held saves took from live by age, put back by three-way merge", "bases": bases, "deletes": []}, open(stage + "/stage.json", "w"), ensure_ascii=False, indent=1)
for name, number in count.items():
    print(number, name)
