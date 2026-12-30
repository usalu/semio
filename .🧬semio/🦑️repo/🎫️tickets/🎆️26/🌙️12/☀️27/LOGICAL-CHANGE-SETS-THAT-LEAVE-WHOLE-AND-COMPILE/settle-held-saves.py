"""settle-held-saves.py: merges every save the hub holds as `stale-writer` with the present text, before the daemon applies it by age after six hours. Clean merges become a stage; conflicts are written out with both versions. Nothing goes live.

usage: python3 -I settle-held-saves.py <stage name>
"""
import hashlib
import json
import os
import subprocess
import sys
import time

ROOT, STORE, HOME = "/Users/ueli/Documents/semio/", "/Users/Shared/semio-store/v1/blobs/", os.path.expanduser("~/.local/share/semio/")
os.chdir(ROOT)


def blob(sha):
    return f"{STORE}{sha[:2]}/{sha}"


def lines(data):
    return [line for line in data.decode("utf8", "replace").split("\n") if line.strip()]


stage, bases = HOME + sys.argv[1], {}
rows = {}
for line in open(".cache/f/held-stale.jsonl", encoding="utf8"):
    if '"stale-writer"' in line:
        row = json.loads(line)
        rows[row["path"], row["sha256"]] = row
for hold in json.load(open(".cache/f/boot/stale-holds.json"))["holds"]:
    path, sha, row = hold["path"], hold["sha256"], rows.get((hold["path"], hold["sha256"]), {})
    due = time.strftime("%d %H:%M", time.localtime(int(hold["hlc"][:13]) / 1000 + 21600))
    live = open(path, "rb").read()
    head = hashlib.sha256(live).hexdigest()
    if not row.get("base") or not all(os.path.exists(blob(name)) for name in (row["base"], sha)):
        print(due, "NO BASE", path)
        continue
    base, mine = open(blob(row["base"]), "rb").read(), open(blob(sha), "rb").read()
    done = subprocess.run(["git", "merge-file", "-p", "-L", "live", "-L", "base", "-L", hold["hlc"][21:], path, blob(row["base"]), blob(sha)], stdout=subprocess.PIPE)
    text, have = done.stdout, set(lines(done.stdout))
    removed_by_save, removed_by_live = set(lines(base)) - set(lines(mine)), set(lines(base)) - set(lines(live))
    lost_live = [line for line in lines(live) if line not in have and line not in removed_by_save]
    lost_mine = [line for line in lines(mine) if line not in have and line not in removed_by_live]
    clean = done.returncode == 0 and not lost_live and not lost_mine
    adds = len(set(lines(mine)) - set(lines(base)))
    print(f"{due} {hold['hlc'][21:]} {'CLEAN' if clean else 'CONFLICTS ' + str(done.returncode)} base {row['base'][:8]} live {head[:8]} save {sha[:8]}; the save alone would take {len([line for line in set(lines(live)) if line not in set(mine.decode('utf8', 'replace').split(chr(10)))])} lines from live and adds {adds}; merge equals live: {text == live} | {path}")
    if clean and text != live:
        target = f"{stage}/tree/{path}"
    elif not clean:
        target = f"{stage}-conflicts/{path}"
    else:
        continue
    os.makedirs(os.path.dirname(target), exist_ok=True)
    open(target, "wb").write(text)
    if clean:
        bases[path] = head
    else:
        open(target + ".live", "wb").write(live)
        open(target + ".save", "wb").write(mine)
        open(target + ".base", "wb").write(base)
if bases:
    json.dump({"version": 1, "id": sys.argv[1], "lane": "agent", "title": "Held saves merged with the present text before they would be applied by age", "bases": bases, "deletes": []}, open(stage + "/stage.json", "w"), ensure_ascii=False, indent=1)
print(len(bases), "in the stage")
