"""🗃️ Judges a folder of texts that machines never published, by checksum in one pass and without asking any machine: each file is the same as live now, the same as a version some machine once sent, in git's history of the last commit, or known nowhere else. Reads only.

Usage: python3 -I unpublished-judge.py <folder with one folder per machine> <table.tsv>; table: machine, state, sha256, bytes, modified, lines new against live, lines live has more, path."""
import collections
import glob
import hashlib
import json
import os
import re
import subprocess
import sys
import time

ROOT = "/Users/ueli/Documents/semio/"


def lines(data):
    return {line.strip() for line in data.decode("utf8", "replace").split("\n") if line.strip()}


def main():
    folder, table = sys.argv[1:3]
    files = []
    for machine in sorted(os.listdir(folder)):
        top = os.path.join(folder, machine)
        if not os.path.isdir(top):
            continue
        for base, folders, names in os.walk(top):
            for name in names:
                path = os.path.join(base, name)
                if name != ".DS_Store" and not name.startswith("._") and os.path.isfile(path) and not os.path.islink(path):
                    data = open(path, "rb").read()
                    files.append([machine, os.path.relpath(path, top), hashlib.sha256(data).hexdigest(), len(data), os.path.getmtime(path), path])
    wanted = {row[2] for row in files}
    sent = set()
    pattern = re.compile(rb'"sha256": ?"([0-9a-f]{64})"')
    for journal in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
        for line in open(journal, "rb"):
            found = pattern.search(line)
            if found and found[1].decode() in wanted:
                sent.add(found[1].decode())
    blobs = {sha for sha in wanted - sent if glob.glob(f"/Users/Shared/semio-store/v1/blobs/{sha[:2]}/{sha}*")}
    git = {}
    unknown = [row for row in files if row[2] not in sent and row[2] not in blobs]
    process = subprocess.run(["git", "hash-object", "--no-filters", "--stdin-paths"], input="\n".join(row[5] for row in unknown).encode(), stdout=subprocess.PIPE, cwd=ROOT)
    names = process.stdout.decode().split()
    known = subprocess.run(["git", "cat-file", "--batch-check=%(objectname) %(objecttype)"], input="\n".join(names).encode(), stdout=subprocess.PIPE, cwd=ROOT, env={**os.environ, "GIT_OPTIONAL_LOCKS": "0", "GIT_NO_LAZY_FETCH": "1"}).stdout.decode().split("\n")
    for row, answer in zip(unknown, known):
        git[row[5]] = answer.endswith(" blob")
    count = collections.Counter()
    with open(table, "w", encoding="utf8") as out:
        for machine, path, sha, size, modified, source in files:
            live = ROOT + path
            now = open(live, "rb").read() if os.path.isfile(live) else None
            state = "live" if now is not None and hashlib.sha256(now).hexdigest() == sha else "sent" if sha in sent else "store" if sha in blobs else "git" if git.get(source) else "nowhere"
            count[machine, state] += 1
            fresh = more = ""
            if state == "nowhere" and size < 4 * 1024 * 1024:
                own = lines(open(source, "rb").read())
                here = lines(now) if now is not None else set()
                fresh, more = len(own - here), len(here - own)
            out.write("\t".join(map(str, [machine, state if now is not None or state != "nowhere" else "nowhere-new", sha, size, time.strftime("%Y-%m-%d %H:%M", time.localtime(modified)), fresh, more, path])) + "\n")
    for machine in sorted({key[0] for key in count}):
        print(machine, {state: count[machine, state] for state in ("live", "sent", "store", "git", "nowhere")}, "all", sum(value for key, value in count.items() if key[0] == machine))


if __name__ == "__main__":
    main()
