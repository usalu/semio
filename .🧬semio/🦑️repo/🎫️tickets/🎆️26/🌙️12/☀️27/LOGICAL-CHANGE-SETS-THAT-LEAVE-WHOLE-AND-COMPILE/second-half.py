"""🧩️ Prepares the second half of a change: the sender of a live file has a newer version of another file that this one needs. Checks the main session's conditions of 27 December (live's version is published, no other machine holds a version nobody published, unless this half only adds lines and merges with that version without a conflict, the merge with live has no conflict and drops only lines the sender itself removed) and writes `<stage>`; puts nothing live. Exit 0: all conditions hold.

Usage: python3 -I second-half.py <stage> <importer>=<target>=<name> …"""
import base64
import glob
import hashlib
import json
import os
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mesh_read

os.environ["SEMIO_REPO_SELF_REINSTALL"] = "off"
ROOT = "/Users/ueli/Documents/semio"
HOME = os.path.expanduser("~/.local/share/semio/")
STORE = "/Users/Shared/semio-store/v1/"
REPO = HOME + "repo/g/f13dd8e56ed6eba9e05594ab897762c9965f540b17ab90b03841f32c0117909f/repo"
MACHINES = [f"g1-m{number:02d}" for number in (1, 2, 3, 6, 7, 8, 10, 11, 14, 15, 16, 17, 18, 20, 21, 22)]


def blob(sha):
    found = glob.glob(STORE + "blobs/" + sha[:2] + "/" + sha + "*")
    return found[0] if found else None


def sha_of(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


def rows_of(path):
    return open(path, encoding="utf8").read().split("\n")


def ask(machine, paths):
    rows = mesh_read.read(machine, paths)
    return machine, rows and {path: row for path, row in rows.items() if row.get("sha256")}


def main():
    os.chdir(ROOT)
    stage, jobs = sys.argv[1], [job.split("=") for job in sys.argv[2:]]
    targets = sorted({target for _, target, _ in jobs})
    wanted = {importer: sha_of(importer) for importer, _, _ in jobs}
    senders, published = {}, {target: {} for target in targets}
    for segment in glob.glob(STORE + "origins/*/segments/*.jsonl"):
        for line in open(segment, encoding="utf8", errors="replace"):
            for path in {*wanted, *targets}:
                if path + '"' in line:
                    event, origin = json.loads(line), segment.split("/")[-3]
                    if event.get("sha256") and path in wanted and event["sha256"] == wanted[path]:
                        senders[path] = min(senders.get(path, ("9",)), (event["hlc"], origin))
                    if event.get("sha256") and path in published:
                        published[path].setdefault(event["sha256"], (event["hlc"], origin))
    answers = dict(ThreadPoolExecutor(4).map(lambda machine: ask(machine, targets), MACHINES))
    silent = [machine for machine, rows in answers.items() if rows is None]
    print(time.strftime("%T"), "no answer:", silent, "| senders", {os.path.basename(os.path.dirname(path)): value[1] for path, value in senders.items()})
    saved, bases, good = HOME + "restore-reads-2026-12-27/", {}, not silent
    for importer, target, name in jobs:
        if target in bases:
            continue
        names = [other for _, path, other in jobs if path == target]
        who, live, history = senders[importer][1], sha_of(target), published[target]
        row = (answers.get(who) or {}).get(target)
        print("\n" + target[-80:], "| live", live[:8], "published" if live in history else "NOT PUBLISHED")
        rivals = []
        for machine, held in answers.items():
            other = (held or {}).get(target)
            if other and other["sha256"] not in history:
                print("   ", machine, other["sha256"][:8], time.strftime("%d %H:%M:%S", time.localtime(other["mtimeMs"] / 1000)), "never published", "= sender's" if row and other["sha256"] == row["sha256"] else "RIVAL")
                if row and other["sha256"] != row["sha256"]:
                    rivals.append((machine, other))
        if not row:
            print("   the sender", who, "does not have it")
            good = False
            continue
        file = saved + row["sha256"]
        open(file, "wb").write(base64.b64decode(row["base64"]))
        theirs = rows_of(file)
        near = min((sha for sha in history if sha != row["sha256"] and blob(sha)), key=lambda sha: len(set(rows_of(blob(sha))) ^ set(theirs)))
        merged = subprocess.run(["git", "merge-file", "-p", "-L", "live", "-L", "base", "-L", who, target, blob(near), file], stdout=subprocess.PIPE)
        text = merged.stdout.decode()
        removed = set(rows_of(blob(near))) - set(theirs)
        lost = [line for line in rows_of(target) if line.strip() and line not in set(text.split("\n")) and line not in removed]
        missing = [name for name in names if name not in text]
        print(f"    {who} {row['sha256'][:8]} edited from {near[:8]} | conflicts {merged.returncode} | live lines lost {len(lost)} | names missing {missing}")
        for line in lost[:5]:
            print("      -", line[:170])
        print(subprocess.run(["diff", "-U0", target, "-"], input=merged.stdout, stdout=subprocess.PIPE).stdout.decode()[:3500])
        adds = not (set(rows_of(target)) - set(text.split("\n")))
        good &= live in history and merged.returncode == 0 and not lost and not missing and (adds or not rivals)
        for machine, other in rivals if adds else []:
            rival, mine = saved + other["sha256"], saved + "merged-" + row["sha256"]
            open(rival, "wb").write(base64.b64decode(other["base64"]))
            open(mine, "wb").write(merged.stdout)
            start = min((sha for sha in history if blob(sha)), key=lambda sha: len(set(rows_of(blob(sha))) ^ set(rows_of(rival))))
            clash = subprocess.run(["git", "merge-file", "-p", mine, blob(start), rival], stdout=subprocess.PIPE).returncode
            print(f"    only adds lines; with the unsent version of {machine}: conflicts {clash}, both saved")
            good &= clash == 0
        place = HOME + stage + "/tree/" + target
        os.makedirs(os.path.dirname(place), exist_ok=True)
        open(place, "wb").write(merged.stdout)
        bases[target] = live
    json.dump({"version": 1, "id": stage, "lane": "agent", "title": "Second half: " + ", ".join(job[2] for job in jobs), "bases": bases, "deletes": []}, open(HOME + stage + "/stage.json", "w"), ensure_ascii=False, indent=1)
    good &= subprocess.run(["python3", "-I", os.path.join(os.path.dirname(os.path.abspath(__file__)), "forbidden.py"), *bases]).returncode == 0
    print(time.strftime("%T"), "ALL CONDITIONS HOLD" if good else "NOT ALL CONDITIONS HOLD")
    return 0 if good else 1


if __name__ == "__main__":
    sys.exit(main())
