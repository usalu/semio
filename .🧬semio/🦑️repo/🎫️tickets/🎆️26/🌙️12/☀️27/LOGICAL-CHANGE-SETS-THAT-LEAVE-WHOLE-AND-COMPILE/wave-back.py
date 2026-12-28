"""🌊️ Puts back at the hub what one machine sent since a time, without touching that machine: for the wave of a worker that starts to publish after days. It reads the journals and decides for each path:

- `back`: live holds the machine's text; the version before the wave comes back, a file it had brought back from a deletion goes, a file it deleted returns.
- `new`: a path nobody ever had; it stays.
- `own`: the machine's own list of blockers; it stays.
- `later`: somebody else wrote another text after the machine (the same text passed on does not count); it stays, and is listed because the machine's text may be inside.
- `same`: live never took the machine's text (held, refused or equal).
- `other`: live holds a text that neither side sent; it stays and is listed.
- `guarded`: below the start program, the helpers, holds or natives; never written, named first.
- `lost`: the version before is no longer in the store; it stays and is listed.

Before anything is written, the machine's text and the text before are copied to `<home>/wave-<machine>-<time>/`. Each file is compared with live once more right before its write and skipped when it moved; returning files go first and get up to two minutes to appear in the hub's journal, then changed ones, then files that go. Without `--write` it only shows. It can be run again while the wave is still coming in.

Usage: python3 -I wave-back.py <machine> <YYYY-MM-DDTHH:MM:SS> [--write] [--only <path part>] [--root <checkout> --store <v1 folder> --home <folder for the copies> --hub <origin>]"""
import collections
import glob
import hashlib
import json
import os
import re
import shutil
import sys
import time

ROOT = "/Users/ueli/Documents/semio"
GUARDED = re.compile(r"/🔁️replica/🧷️sidecars/|/🔁️replica/🥾️entry/|/✋️holds/|/📥️installation/🏛️native|(^|/)(AGENTS|CLAUDE)\.md$|\.(dylib|so|dll|node|exe)$")
WAIT = 120


def option(name, fallback):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else fallback


def clock(stamp):
    return time.strftime("%d %H:%M:%S", time.localtime(int(stamp[:13]) / 1000))


def events(store):
    for journal in glob.glob(store + "/origins/*/segments/*.jsonl"):
        origin = journal.split("/")[-3]
        with open(journal, encoding="utf8", errors="replace") as lines:
            for line in lines:
                try:
                    event = json.loads(line)
                except ValueError:
                    continue
                path = event.get("path") or ""
                if event.get("hlc") and path and not path.startswith((".git/", ".cache/")):
                    yield origin, event


def content(event):
    return event.get("sha256") if event and event.get("operation") == "put" else None


def judge(path, theirs, before, machine, live, stored):
    mine, target = content(theirs), content(before)
    if path.endswith(f"/🚧️blockers/{machine}.jsonl"):
        return "own"
    if before is None:
        return "new" if mine is not None else "same"
    if before["hlc"] > theirs["hlc"]:
        return "same" if live == target and theirs.get("base") == target else "later"
    if live == target:
        return "same"
    if live != mine:
        return "other"
    if GUARDED.search("/" + path):
        return "guarded"
    return "back" if target is None or stored(target) else "lost"


def survey(root, store, machine, since):
    wave, sent = {}, {}
    for origin, event in events(store):
        if origin == machine and event["hlc"] >= since:
            first, texts = sent.setdefault(event["path"], [event["hlc"], set()])
            sent[event["path"]][0] = min(first, event["hlc"])
            texts.add(content(event))
            if event["path"] not in wave or event["hlc"] > wave[event["path"]]["hlc"]:
                wave[event["path"]] = event
    before = {}
    for origin, event in events(store):
        path = event["path"]
        echo = path in wave and event["hlc"] > sent[path][0] and content(event) in sent[path][1]
        if path in wave and not echo and not (origin == machine and event["hlc"] >= since) and (path not in before or event["hlc"] > before[path]["hlc"]):
            before[path] = event

    def blob(sha):
        found = glob.glob(f"{store}/blobs/{sha[:2]}/{sha}*")
        return found[0] if found else None

    rows = []
    for path, theirs in sorted(wave.items()):
        file = os.path.join(root, path)
        live = hashlib.sha256(open(file, "rb").read()).hexdigest() if os.path.isfile(file) else None
        rows.append({"path": path, "verdict": judge(path, theirs, before.get(path), machine, live, blob), "hlc": theirs["hlc"], "theirs": content(theirs), "before": content(before.get(path)), "base": theirs.get("base"), "live": live, "executable": bool((before.get(path) or {}).get("executable"))})
    return rows, blob


def save(rows, blob, folder):
    for side in ("theirs", "before"):
        for row in rows:
            source = blob(row[side]) if row[side] else None
            if source:
                target = os.path.join(folder, side, row["path"])
                os.makedirs(os.path.dirname(target), exist_ok=True)
                shutil.copyfile(source, target)
    json.dump(rows, open(folder + "/rows.json", "w"), ensure_ascii=False, indent=1)


def put(root, row, blob):
    file = os.path.join(root, row["path"])
    held = hashlib.sha256(open(file, "rb").read()).hexdigest() if os.path.isfile(file) else None
    if held != row["live"]:
        return "moved"
    if row["before"] is None:
        os.unlink(file)
        return "gone"
    os.makedirs(os.path.dirname(file), exist_ok=True)
    part = file + ".tmp-wave"
    shutil.copyfile(blob(row["before"]), part)
    if hashlib.sha256(open(part, "rb").read()).hexdigest() != row["before"]:
        os.unlink(part)
        return "damaged in the store"
    os.chmod(part, 0o755 if row["executable"] else 0o644)
    os.replace(part, file)
    return "back"


def published(store, hub, paths, since):
    left, end = set(paths), time.time() + WAIT
    while left and time.time() < end:
        for journal in glob.glob(f"{store}/origins/{hub}/segments/*.jsonl"):
            if os.path.getmtime(journal) >= since:
                with open(journal, encoding="utf8", errors="replace") as lines:
                    left -= {event["path"] for event in (json.loads(line) for line in lines if line.startswith("{") and line.endswith("}\n")) if event.get("path") in left and int(event["hlc"][:13]) / 1000 >= since}
        if left:
            time.sleep(5)
    return left


def main():
    machine, moment = sys.argv[1], sys.argv[2]
    root, store = option("--root", ROOT), option("--store", "/Users/Shared/semio-store/v1")
    home, hub, only = option("--home", os.path.expanduser("~/.local/share/semio")), option("--hub", "g1-server"), option("--only", "")
    since = f"{int(time.mktime(time.strptime(moment, '%Y-%m-%dT%H:%M:%S')) * 1000)}"
    rows, blob = survey(root, store, machine, since)
    rows = [row for row in rows if only in row["path"]]
    kinds = collections.Counter(row["verdict"] for row in rows)
    print(time.strftime("%T"), machine, "since", moment, "|", len(rows), "paths |", dict(kinds))
    for verdict in ("guarded", "lost", "other", "later"):
        for row in [row for row in rows if row["verdict"] == verdict][:40]:
            print(f"  {verdict.upper()} {clock(row['hlc'])} {row['path']} theirs {(row['theirs'] or 'delete')[:8]} before {(row['before'] or 'none')[:8]} live {(row['live'] or 'none')[:8]}")
    back = [row for row in rows if row["verdict"] == "back"]
    if back:
        print("  of the", len(back), "to put back,", sum(row["base"] == row["before"] and row["before"] is not None for row in back), "name the version before as their base; that does not prove their author saw it")
    for row in back[:12]:
        print(f"  BACK {row['path']} {(row['theirs'] or 'delete')[:8]} -> {(row['before'] or 'no file')[:8]}")
    if len(back) > 12:
        print("  … and", len(back) - 12, "more")
    if "--write" not in sys.argv:
        print("shown only, nothing written")
        return 0
    name = f"wave-{machine}-{time.strftime('%m%d-%H%M%S')}"
    save(rows, blob, os.path.join(home, name))
    print("both texts saved in", os.path.join(home, name))
    results, start = collections.Counter(), time.time() - 1
    returning = [row for row in back if row["live"] is None]
    for row in returning:
        results[put(root, row, blob)] += 1
    waiting = published(store, hub, [row["path"] for row in returning], start) if returning else set()
    if waiting:
        print("   returned, not yet in the hub's journal:", len(waiting))
    for row in sorted((row for row in back if row["live"] is not None), key=lambda row: row["before"] is None):
        results[put(root, row, blob)] += 1
    print(time.strftime("%T"), "result", dict(results))
    return 0 if set(results) <= {"back", "gone"} else 1


if __name__ == "__main__":
    sys.exit(main())
