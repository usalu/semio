"""half-sets.py: counts puts that reached the fleet while a file they name was not published, by replaying all journals in clock order.

usage: python3 -I half-sets.py [--since "YYYY-MM-DD HH:MM"] [--until "YYYY-MM-DD HH:MM"] [--only <regex of source paths>] [--list <file.tsv>]
A half is one put of a source whose literal relative reference (import, export from, import(), #[path], include_str!/include_bytes!) names a path that no machine had published at that moment. It ends when the path is published, when a newer version of the source no longer names it, or never. Reads only.
"""
import argparse
import collections
import glob
import json
import os
import posixpath
import re
import sys
import time

ROOT, STORE = "/Users/ueli/Documents/semio/", "/Users/Shared/semio-store/v1/"
TS = re.compile(r'''(?:\bfrom\s*|\bimport\s*\(\s*|^\s*import\s*)["'](\.{1,2}/[^"'\n]+)["']''', re.M)
RS = re.compile(r'''#\[path\s*=\s*"([^"\n]+)"\]|include_(?:str|bytes)!\(\s*"([^"\n]+)"\s*,?\s*\)''')
SKIP = re.compile(r"(^|/)(🧪️tests/🧫️fixtures|📤️dist|dist|target|node_modules|🤖️generated|🗑️generated)(/|$)|^\.🧬semio/|^\.git/|^\.cache/")
STEPS = ((10, "up to 10 s"), (60, "up to 1 min"), (300, "up to 5 min"), (900, "up to 15 min"), (3600, "up to 1 h"), (1e12, "later than 1 h"))


def blank_comments(text):
    return re.sub(r"/\*.*?\*/|(?m-s:^[^\S\n]*//.*$)", lambda hit: re.sub(r"[^\n]", " ", hit[0]), text, flags=re.S)


def plain(s):
    try:return re.sub(r"\\u\{([0-9a-fA-F]+)\}|\\u([0-9a-fA-F]{4})",lambda k:chr(int(k[1] or k[2],16)),s).encode("utf-16","surrogatepass").decode("utf-16")
    except(ValueError,OverflowError):return s
def names(path, text):
    base = posixpath.dirname(path)
    if path.endswith("Cargo.toml"):
        text = re.sub(r"(?m)#.*$", "", text)
        members = re.search(r"(?m)^members\s*=\s*\[(.*?)\]", text, re.S)
        found = set(re.findall(r'\bpath\s*=\s*"([^"\n]+)"', text)) | set(re.findall(r'"([^"\n]+)"', members[1]) if members else ())
        return {posixpath.normpath(posixpath.join(base, spec if spec.endswith(".rs") else spec + "/Cargo.toml")) for spec in found if "*" not in spec}
    text = blank_comments(text)
    if path.endswith(".rs"):
        found = {a or b for a, b in RS.findall(text)}
    else:
        found = {plain(spec.split("?")[0]) for spec in TS.findall(text)}
    return {posixpath.normpath(posixpath.join(base, spec)) for spec in found if re.search(r"\.\w+$", spec)}


def blob(sha):
    try:
        with open(f"{STORE}blobs/{sha[:2]}/{sha}", encoding="utf8") as source:
            return source.read()
    except (OSError, UnicodeDecodeError):
        return None


def moment(text):
    return time.mktime(time.strptime(text, "%Y-%m-%d %H:%M"))


def main():
    options = argparse.ArgumentParser()
    options.add_argument("--since", type=moment, default=time.time() - 86400)
    options.add_argument("--until", type=moment, default=time.time())
    options.add_argument("--only", type=re.compile, default=re.compile(r"\.(ts|tsx|mts|mjs|js|rs)$"))
    options.add_argument("--list")
    options = options.parse_args()
    events = []
    for file in glob.glob(STORE + "origins/*/segments/*.jsonl"):
        origin = file.split("/")[-3]
        with open(file, encoding="utf8", errors="replace") as lines:
            for line in lines:
                if '"path":".🧬semio/' in line or '"path":".git/' in line or '"path":".cache/' in line:
                    continue
                try:
                    row = json.loads(line)
                except ValueError:
                    continue
                path = row.get("path") or ""
                if row.get("hlc") and path and row.get("operation") in ("put", "delete", "link"):
                    events.append((row["hlc"], origin, sys.intern(path), row["operation"], row.get("sha256"), row.get("base") is not None))
    events.sort(key=lambda row: row[0])
    first = {}
    for _, _, path, operation, _, base in events:
        first.setdefault(path, operation == "put" and not base)
    there, halves, waiting, by_source = {}, [], collections.defaultdict(list), {}
    judged = gone = 0

    def published(path):
        known = there.get(path)
        if known is not None:
            return known
        return not first[path] if path in first else os.path.exists(ROOT + path)

    for hlc, origin, path, operation, sha, _ in events:
        at = int(hlc[:13]) / 1000
        if operation == "delete":
            there[path] = False
        else:
            there[path] = True
            for half in waiting.pop(path, ()):
                half["left"].discard(path)
                if not half["left"] and half["end"] is None:
                    half["end"], half["how"], half["by"] = at, "arrived", origin
        old = by_source.pop(path, None)
        if old is not None and old["end"] is None:
            old["end"], old["how"], old["by"] = at, "replaced", origin
        if operation != "put" or not options.since <= at < options.until or not options.only.search(path) or SKIP.search(path) or not sha:
            continue
        text = blob(sha)
        if text is None:
            gone += 1
            continue
        judged += 1
        missing = {name for name in names(path, text) if not name.startswith("..") and not SKIP.search(name) and not published(name)}
        if missing:
            half = {"at": at, "origin": origin, "path": path, "missing": sorted(missing), "left": set(missing), "end": None, "how": "open", "by": ""}
            halves.append(half)
            by_source[path] = half
            for name in missing:
                waiting[name].append(half)
    print(f"window {time.strftime('%d %H:%M', time.localtime(options.since))} to {time.strftime('%d %H:%M', time.localtime(options.until))}: {judged} source puts judged, {gone} contents gone, {len(halves)} left half")
    steps, seconds = collections.Counter(), []
    for half in halves:
        if half["end"] is None:
            steps["still open"] += 1
            continue
        took = half["end"] - half["at"]
        seconds.append(took)
        steps[next(name for limit, name in STEPS if took <= limit)] += 1
    for name in [name for _, name in STEPS] + ["still open"]:
        print(f"{steps[name]:6} {name}")
    harmful = [half for half in halves if (half["end"] or time.time()) - half["at"] > 60]
    groups = {(half["origin"], tuple(half["missing"]), int(half["at"] // 300)) for half in harmful}
    print(f"longer than 1 min: {len(harmful)} puts, {len(groups)} different sets, {sum((half['end'] or time.time()) - half['at'] for half in harmful) / 3600:.1f} h of half state in total")
    print("ended by:", dict(collections.Counter(half["how"] for half in halves)), "by machine:", collections.Counter(half["origin"] for half in harmful).most_common(12))
    if options.list:
        with open(options.list, "w", encoding="utf8") as target:
            for half in halves:
                target.write("\t".join([time.strftime("%d %H:%M:%S", time.localtime(half["at"])), half["origin"], str(int((half["end"] or time.time()) - half["at"])), half["how"], half["by"], half["path"], " ".join(half["missing"])]) + "\n")


main()
