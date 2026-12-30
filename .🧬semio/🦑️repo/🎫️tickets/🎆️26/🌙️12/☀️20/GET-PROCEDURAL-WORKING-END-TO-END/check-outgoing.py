#!/usr/bin/env python3
"""🛫️ Prints what would be wrong with publishing the local edits of this replica now; silent apart from the summary line when nothing is.

Read-only and small: walks the files written since the last own publish and reads the replica state and the store journals; no git index.
CHECK_OUTGOING_LIST names a file that receives the outgoing paths. Exit code 0 without problems, 1 with problems.
Usage: python3 -I check-outgoing.py [--accept PATH ...]   (--accept records a reviewed finding until the file or its head changes)
@see ./publication-1222.md
"""

import collections
import datetime
import glob
import hashlib
import json
import os
import re
import subprocess
import sys

try:
    import resource
except ImportError:
    resource = None

HERE = os.path.dirname(os.path.abspath(__file__))
REVIEWED = os.path.join(HERE, "check-outgoing-reviewed.json")
LIST = os.environ.get("CHECK_OUTGOING_LIST", "")


def repository_root():
    at = HERE
    while not os.path.isfile(os.path.join(at, ".cache", "f", "machine.json")):
        parent = os.path.dirname(at)
        if parent == at:
            sys.exit("no .cache/f/machine.json above " + HERE)
        at = parent
    return at


ROOT = repository_root()
with open(os.path.join(ROOT, ".cache", "f", "machine.json"), encoding="utf-8") as handle:
    MACHINE = json.load(handle)
ORIGIN, STORE = MACHINE["originId"], os.path.join(MACHINE["storeRoot"], "v1")


def local(path):
    return os.path.join(ROOT, *path.split("/"))


def read(path):
    try:
        with open(local(path), "rb") as handle:
            return handle.read()
    except OSError:
        return None


def digest(data):
    return hashlib.sha256(data).hexdigest()


def blob(sha):
    if not sha:
        return None
    try:
        with open(os.path.join(STORE, "blobs", sha[:2], sha), "rb") as handle:
            data = handle.read()
    except OSError:
        return None
    return data if digest(data) == sha else None


def git(*arguments, data=None):
    environment = dict(os.environ, GIT_OPTIONAL_LOCKS="0")
    return subprocess.run(["git", "-C", ROOT, "-c", "core.quotepath=off", *arguments], input=data, capture_output=True, env=environment, check=False).stdout


def millis(hlc):
    return int(hlc.split("-")[0])


def origin_of(hlc):
    return hlc.split("-", 2)[2]


def moment(hlc):
    return datetime.datetime.fromtimestamp(millis(hlc) / 1000).strftime("%m-%d %H:%M")


SKIPPED = {".git", ".cache", ".nx", "node_modules", "target", "dist", "⚡️cache", "🗑️generated"}


def segments(origin="*"):
    found = glob.glob(os.path.join(glob.escape(STORE), "origins", origin, "segments", "*.jsonl"))
    if not found:
        sys.exit("the store has no readable journal: " + STORE)
    return found


def events(label):
    found = segments()
    for number, segment in enumerate(found, 1):
        if number % 50 == 0:
            print(f"{label} {number}/{len(found)}", file=sys.stderr)
        with open(segment, encoding="utf-8", errors="replace") as handle:
            for line in handle:
                try:
                    event = json.loads(line)
                    event["path"], event["hlc"], event["operation"]
                except (ValueError, KeyError):
                    continue
                yield event


def last_publish():
    latest = 0
    for segment in segments(ORIGIN):
        with open(segment, encoding="utf-8", errors="replace") as handle:
            for line in handle:
                if '"hlc":"' in line:
                    latest = max(latest, int(line.split('"hlc":"', 1)[1].split("-", 1)[0]))
    return latest


def journals(wanted, since):
    heads, versions, theirs, gone, present = {}, collections.defaultdict(set), {}, {}, set()
    for event in events("journals"):
        path, hlc = event["path"], event["hlc"]
        record = (hlc, event["operation"], event.get("sha256"))
        if path in wanted:
            for key in ("sha256", "base"):
                if event.get(key):
                    versions[path].add(event[key])
            if path not in heads or hlc > heads[path][0]:
                heads[path] = record
            if origin_of(hlc) != ORIGIN and millis(hlc) > since and (path not in theirs or hlc < theirs[path][0]):
                theirs[path] = (hlc, event.get("base"))
        mark = hash(path)
        if mark in present or path.startswith((".git/", ".cache/")) or "/node_modules/" in path:
            continue
        if path not in gone and os.path.lexists(local(path)):
            present.add(mark)
        elif path not in gone or hlc > gone[path][0]:
            gone[path] = record
    for path, record in gone.items():
        heads.setdefault(path, record)
    return heads, versions, theirs, gone


def touched(since):
    found, stack = set(), [""]
    while stack:
        folder = stack.pop()
        try:
            with os.scandir(local(folder) if folder else ROOT) as entries:
                for entry in entries:
                    path = f"{folder}/{entry.name}" if folder else entry.name
                    if entry.is_dir(follow_symlinks=False):
                        if entry.name not in SKIPPED:
                            stack.append(path)
                    elif entry.is_file(follow_symlinks=False) and entry.stat(follow_symlinks=False).st_mtime * 1000 > since:
                        found.add(path)
        except OSError:
            continue
    return found


def ignored(paths):
    listed = git("check-ignore", "--no-index", "-z", "--stdin", data="".join(path + "\0" for path in paths).encode())
    return set(listed.decode("utf-8", "replace").split("\0"))


def held_back(since, heads):
    paths = set()
    for name in ("unpublished-edits.jsonl.old", "unpublished-edits.jsonl"):
        try:
            handle = open(os.path.join(ROOT, ".cache", "f", name), encoding="utf-8", errors="replace")
        except OSError:
            continue
        with handle:
            for line in handle:
                try:
                    row = json.loads(line)
                except ValueError:
                    continue
                if row.get("atMs", 0) < since:
                    continue
                path, winner = row["path"], row.get("winner")
                paths.add(path)
                if winner and (path not in heads or winner["hlc"] > heads[path][0]):
                    heads[path] = (winner["hlc"], "put" if winner.get("sha256") else "delete", winner.get("sha256"))
    return paths


def lines(data):
    return collections.Counter(line.strip() for line in data.decode("utf-8", "replace").split("\n") if len(line.strip()) > 3)


def total(counter):
    return sum(counter.values())


def deletions(gone, reviewed):
    for path, (hlc, operation, _) in sorted(gone.items()):
        if operation != "delete" and not os.path.lexists(local(path)) and reviewed.get(path) != ["missing", hlc]:
            yield path, ["missing", hlc], f"DELETION {path} (fleet head {moment(hlc)} {origin_of(hlc)})"


def foreign_versions(candidates, heads, versions, theirs, reviewed):
    for path in sorted(candidates):
        head = heads.get(path)
        if not head or head[1] != "put" or origin_of(head[0]) == ORIGIN or path not in theirs or os.path.basename(path) == "Cargo.lock":
            continue
        mine = read(path)
        if mine is None or digest(mine) == head[2] or reviewed.get(path) == [digest(mine), head[0]]:
            continue
        key, who = [digest(mine), head[0]], f"{origin_of(head[0])} {moment(head[0])}"
        if digest(mine) in versions[path]:
            yield path, key, f"STALE {path}: an older published version, {who} is newer"
            continue
        other = blob(head[2])
        if other is None:
            yield path, key, f"UNCHECKABLE {path} (the version of {who} is not in the store)"
            continue
        if b"\0" in mine or b"\0" in other:
            yield path, key, f"BINARY {path} differs from the version of {who}"
            continue
        have, want, before = lines(mine), lines(other), blob(theirs[path][1])
        if before is None:
            absent = total(want - have)
            if absent and absent * 5 >= total(want):
                yield path, key, f"NO-COMMON-VERSION {path}: lacks {absent} of {total(want)} lines of {who}"
            continue
        base = lines(before)
        added, removed = want - base, base - want
        absent = total(added - have)
        returned = sum(min(count, max(0, have[line] - want[line])) for line, count in removed.items())
        if absent or returned:
            share = (absent + returned) / max(1, total(added) + total(removed))
            yield path, key, f"LACKS-THEIRS {share:4.0%} {path}: {absent} of {total(added)} added lines of {who} absent, {returned} of {total(removed)} removed lines back"


RUST = [(re.compile(r'^\s*#\[path\s*=\s*"([^"]+)"\]', re.M), ""), (re.compile(r'\binclude_(?:str|bytes)!\(\s*"([^"]+)"\s*\)'), "")]
SCRIPT = re.compile(r'^\s*(?:(?:import|export)\b[^;\'"`]*?(?:\bfrom\s*)?|\}\s*from\s*|(?:const|let)\b[^=\n]*=\s*await\s+import\(\s*)["\'](\.{1,2}/[^"\'?#]+)["\']', re.M)
CARGO = re.compile(r'^[^#\n]*?\bpath\s*=\s*"([^"]+)"', re.M)
INLINE = re.compile(r"\bmod\s+(\w+)\s*\{")


def missing_targets(path):
    data = read(path)
    if data is None:
        return
    name, folder = os.path.basename(path), os.path.dirname(local(path))
    if name.endswith(".rs"):
        patterns, endings = [pattern for pattern, _ in RUST], [""]
    elif name.endswith((".ts", ".tsx", ".mts", ".mjs", ".js")):
        patterns, endings = [SCRIPT], ["", ".ts", ".tsx", ".mjs", ".js", ".d.ts", "/index.ts", "/index.js"]
    elif name == "Cargo.toml":
        patterns, endings = [CARGO], [""]
    else:
        return
    text = data.decode("utf-8", "replace")
    inline = INLINE.findall(text) if name.endswith(".rs") else []
    bases = [folder] + [os.path.join(folder, one) for one in inline] + [os.path.join(folder, one, two) for one in inline for two in inline if one != two]
    for pattern in patterns:
        for match in pattern.finditer(text):
            wanted = match.group(1)
            if "\\u" in wanted:
                wanted = json.loads(f'"{wanted}"')
            targets = [os.path.normpath(os.path.join(base, wanted)) for base in bases]
            candidates = [target + ending for target in targets for ending in endings]
            if wanted.endswith(".js"):
                candidates += [target[:-3] + ending for target in targets for ending in (".ts", ".tsx")]
            if "$" not in wanted and not any(os.path.exists(candidate) for candidate in candidates):
                yield wanted


def half_arrived(paths, heads, reviewed):
    for path in sorted(paths):
        if "/🎫️tickets/" in path or "/🧫️fixtures/" in path:
            continue
        wanted = sorted(set(missing_targets(path)))
        key = ["module", *wanted]
        if wanted and reviewed.get(path) != key:
            head, data = heads.get(path), read(path)
            source = f"as received from {origin_of(head[0])} {moment(head[0])}" if head and origin_of(head[0]) != ORIGIN and data is not None and digest(data) == head[2] else "local edit"
            yield path, key, f"HALF-ARRIVED {path} ({source}) lacks {len(wanted)} referenced file(s), first {wanted[0]}"


def main(arguments):
    if arguments and (arguments[0] != "--accept" or len(arguments) < 2):
        sys.exit(__doc__)
    accept = set(arguments[1:])
    try:
        with open(REVIEWED, encoding="utf-8") as handle:
            reviewed = json.load(handle)
    except OSError:
        reviewed = {}
    published = last_publish()
    candidates = touched(published)
    held = {}
    candidates |= held_back(published, held)
    candidates = {path for path in candidates if not path.startswith((".git/", ".cache/"))}
    heads, versions, theirs, gone = journals(candidates, published)
    for path, record in held.items():
        if path not in heads or record[0] > heads[path][0]:
            heads[path] = record
    candidates -= ignored(sorted(path for path in candidates if path not in heads))
    outgoing = sorted(path for path in candidates if path not in heads or digest(read(path) or b"") != heads[path][2])
    day = published
    arrived = {path for path in candidates if path in heads and heads[path][1] == "put" and millis(heads[path][0]) >= day and origin_of(heads[path][0]) != ORIGIN}
    findings = []
    findings += deletions(gone, reviewed)
    findings += sorted(foreign_versions(outgoing, heads, versions, theirs, reviewed), key=lambda found: -int(found[2].split()[1][:-1]) if found[2].startswith("LACKS-THEIRS") else 0)
    findings += half_arrived(set(outgoing) | arrived, heads, reviewed)
    for path, key, text in findings:
        if path in accept:
            reviewed[path] = key
        else:
            print(text)
    if accept:
        with open(REVIEWED, "w", encoding="utf-8") as handle:
            json.dump(reviewed, handle, ensure_ascii=False, indent=1, sort_keys=True)
    if LIST:
        with open(LIST, "w", encoding="utf-8") as handle:
            handle.writelines(path + "\n" for path in outgoing)
    left = sum(path not in accept for path, _, _ in findings)
    peak = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss // (1 << 20 if sys.platform == "darwin" else 1 << 10) if resource else 0
    print(f"{left} problem(s), {len(outgoing)} outgoing of {len(candidates)} touched, peak {peak} MB, last own publish {moment(str(published) + '-0-' + ORIGIN) if published else 'unknown'}", file=sys.stderr)
    return 1 if left else 0


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    sys.exit(main(sys.argv[1:]))
