"""📬️ Asks ONE machine for everything below a folder that changed there since a time and that nobody has published: the rest of a wave in one question instead of file by file. It walks with the mesh verb `listing`, reads the changed files, merges each three-way with live and writes `<stage>`; nothing goes live.

Usage: python3 -I unsent-since.py <machine> <YYYY-MM-DDTHH:MM> <folder> <stage>"""
import base64
import glob
import hashlib
import json
import os
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from urllib.parse import unquote

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mesh_read

ROOT = "/Users/ueli/Documents/semio"
HOME = os.path.expanduser("~/.local/share/semio/")
STORE = "/Users/Shared/semio-store/v1/"
SKIP = {"node_modules", "target", "🗑️generated", "dist", ".cache"}


def listing(machine, folders):
    for _ in range(3):
        try:
            done = subprocess.run([mesh_read.REPO, "fleet", "mesh", "call", machine, "listing", "--json", "--language=en", "--input=" + json.dumps({"dirs": folders}, ensure_ascii=False)], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, timeout=150).stdout.decode("utf8", "replace")
            result = json.loads(done[done.index("{"):])["result"]
            return [(unquote(row["dir"]), [(unquote(entry[0]), entry[1], entry[3]) for entry in row.get("entries") or []]) for row in result["rows"]], [unquote(rest if isinstance(rest, str) else rest["dir"]) for rest in result.get("rest") or []]
        except Exception:
            continue
    return [], []


def blob(sha):
    path = f"{STORE}blobs/{sha[:2]}/{sha}"
    return path if os.path.exists(path) else next(iter(glob.glob(path + "*")), None)


def lines(path):
    return open(path, encoding="utf8", errors="replace").read().split("\n")


def main():
    os.chdir(ROOT)
    machine, moment, top, stage = sys.argv[1:5]
    since = time.mktime(time.strptime(moment, "%Y-%m-%dT%H:%M")) * 1000
    todo, changed, folders = [top], [], 0
    while todo:
        parts = [todo[start:start + 60] for start in range(0, len(todo), 60)]
        todo = []
        for rows, rest in ThreadPoolExecutor(3).map(lambda part: listing(machine, part), parts):
            todo += rest
            for folder, entries in rows:
                folders += 1
                for name, kind, modified in entries:
                    path = f"{folder}/{name}"
                    if kind == "d" and name not in SKIP:
                        todo.append(path)
                    elif kind == "f" and modified >= since:
                        changed.append(path)
        print(time.strftime("%T"), folders, "folders,", len(changed), "changed files,", len(todo), "folders to go", flush=True)
    rows = mesh_read.read(machine, changed) if changed else {}
    if rows is None:
        print("no clean answer for the files")
        return 1
    history = {path: {} for path in changed}
    for journal in glob.glob(STORE + "origins/*/segments/*.jsonl"):
        for line in open(journal, encoding="utf8", errors="replace"):
            if '"put"' in line:
                event = json.loads(line)
                if event["path"] in history and event.get("sha256"):
                    history[event["path"]].setdefault(event["sha256"], event["hlc"])
    bases, saved = {}, HOME + stage + "-theirs/"
    os.makedirs(saved, exist_ok=True)
    for path in sorted(changed):
        row = rows[path]
        if not row.get("sha256") or row["sha256"] in history[path]:
            continue
        file = saved + row["sha256"]
        open(file, "wb").write(base64.b64decode(row["base64"]))
        live, text, note = None, open(file, "rb").read(), "new"
        if os.path.exists(path):
            live = hashlib.sha256(open(path, "rb").read()).hexdigest()
            known = [sha for sha in history[path] if blob(sha)]
            near = min(known, key=lambda sha: len(set(lines(blob(sha))) ^ set(lines(file)))) if known else None
            if near is None:
                note = "no known ancestor, left out"
            else:
                merged = subprocess.run(["git", "merge-file", "-p", path, blob(near), file], stdout=subprocess.PIPE)
                gone = set(lines(blob(near))) - set(lines(file))
                lost = [line for line in lines(path) if line.strip() and line not in set(merged.stdout.decode("utf8", "replace").split("\n")) and line not in gone]
                note = "built on live" if near == live else f"merged from {near[:8]}"
                note += f", conflicts {merged.returncode}, live lines lost {len(lost)}"
                text = merged.stdout if merged.returncode == 0 and not lost else None
        print("  ", time.strftime("%T", time.localtime(row["mtimeMs"] / 1000)), row["sha256"][:8], note, path[len(top) + 1:])
        if text is not None and "left out" not in note:
            target = f"{HOME}{stage}/tree/{path}"
            os.makedirs(os.path.dirname(target), exist_ok=True)
            open(target, "wb").write(text)
            bases[path] = live
    if bases:
        json.dump({"version": 1, "id": stage, "lane": "agent", "title": f"Not yet sent by {machine} since {moment}", "bases": bases, "deletes": []}, open(f"{HOME}{stage}/stage.json", "w"), ensure_ascii=False, indent=1)
    print(time.strftime("%T"), len(bases), "files in", stage)
    return 0


if __name__ == "__main__":
    sys.exit(main())
