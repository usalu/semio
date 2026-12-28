"""🚨️ Alarm for merged lines that disappear from live although the author of the new version never saw them. Reads the journals, the hold list of this machine and live; writes only its log.

usage: python3 -I lost-merge-alarm.py --hours 24            one pass over the last hours
       python3 -I lost-merge-alarm.py --watch [--minutes 60]  every 30 s, logs each new finding, exit 1 on a grave one (a hub merge lost lines, or built on a held version)

A put is looked at when the version that counted before it (the newest put this machine did not hold) is neither its base nor its content.
The common ancestor is found by walking the author's own line back over held versions. Lost are lines of the version that counted, missing in the put, not in the ancestor, and missing on live now.
A put that names the right base but carries older content is a revert: lines that one of the last versions of another machine added are gone, and lines it had removed are back.
The watch keeps its state (what it has looked at and until when), so a new start judges everything that came in between and repeats nothing.
It also says every version this machine holds with the moment it would take it by itself, and wakes somebody 90 minutes before.
"""
import glob
import hashlib
import json
import os
import sys
import time

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), *[".."] * 7))
STORE = "/Users/Shared/semio-store/v1/"
HELD = os.path.join(ROOT, ".cache/f/held-stale.jsonl")
HOLDS = os.path.join(ROOT, ".cache/f/boot/stale-holds.json")
HOLD_SECONDS, WARN_SECONDS = 21600, 5400
LOG = os.path.expanduser("~/.local/share/semio/lost-merge-alarm.jsonl")
STATE = os.path.expanduser("~/.local/share/semio/lost-merge-alarm-state.json")
LIMIT, TAIL, SKIP = 2 * 1024 * 1024, 60_000_000, (".lock", ".png", ".wasm", ".xlsx", ".jsonl", ".rej")
INDEX_SECONDS = 9 * 86400


def number(name, fallback):
    return float(sys.argv[sys.argv.index(name) + 1]) if name in sys.argv else fallback


def moment(ms):
    return time.strftime("%d %H:%M:%S", time.localtime(ms / 1000))


class Tail:
    """📜️ The new whole lines of files that only grow."""

    def __init__(self):
        self.at = {}

    def lines(self, file, start=0):
        try:
            size = os.path.getsize(file)
        except OSError:
            return
        at = self.at.get(file, max(0, start))
        if size < at:
            at = 0
        if size == at:
            return
        with open(file, "rb") as handle:
            handle.seek(at)
            data = handle.read(size - at)
        end = data.rfind(b"\n") + 1
        self.at[file] = at + end
        for line in data[:end].split(b"\n"):
            if line:
                yield line


class Watch:
    def __init__(self):
        self.tail, self.history, self.held, self.seen, self.cache = Tail(), {}, {}, set(), {}

    def read(self):
        fresh = []
        for file in glob.glob(STORE + "origins/*/segments/*.jsonl"):
            try:
                if file not in self.tail.at and time.time() - os.path.getmtime(file) > INDEX_SECONDS:
                    continue
            except OSError:
                continue
            origin = file.split("/")[-3]
            for line in self.tail.lines(file):
                try:
                    event = json.loads(line)
                except ValueError:
                    continue
                path = event.get("path") or ""
                if event.get("operation") not in ("put", "delete") or path.endswith(SKIP) or path.startswith((".git/", ".cache/")):
                    continue
                row = (event["hlc"], origin, event["operation"], event.get("base"), event.get("sha256"))
                self.history.setdefault(path, []).append(row)
                fresh.append((path, row))
        for line in self.tail.lines(HELD, os.path.getsize(HELD) - TAIL if os.path.exists(HELD) else 0):
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if row.get("path") and row.get("hlc"):
                self.held.setdefault(row["path"], {})[row["hlc"]] = row
        for path in {path for path, _ in fresh}:
            self.history[path].sort()
        return fresh

    def lines(self, sha):
        if sha is None:
            return set()
        if sha not in self.cache:
            if len(self.cache) > 4000:
                self.cache.clear()
            try:
                file = STORE + "blobs/" + sha[:2] + "/" + sha
                data = open(file, "rb").read() if os.path.getsize(file) <= LIMIT else None
            except OSError:
                data = None
            self.cache[sha] = None if data is None or b"\0" in data else {line for line in (raw.strip() for raw in data.decode("utf8", "replace").split("\n")) if len(line) > 3}
        return self.cache[sha]

    def judge(self, path, row):
        hlc, origin, operation, base, sha = row
        held = self.held.get(path, {})
        if operation != "put" or hlc in held:
            return None
        earlier = [entry for entry in self.history[path] if entry[0] < hlc]
        counted = next((entry for entry in reversed(earlier) if entry[0] not in held), None)
        if counted is None or counted[2] != "put" or counted[4] == sha:
            return None
        if counted[4] == base:
            return self.reverted(path, row, [entry for entry in earlier if entry[0] not in held and entry[2] == "put"])
        if counted[1] == origin:
            return None
        ancestor, through = base, []
        by_content = {entry[4]: entry for entry in earlier if entry[0] in held}
        while ancestor in by_content and ancestor not in through:
            through.append(ancestor)
            ancestor = by_content[ancestor][3]
        before, own, old = self.lines(counted[4]), self.lines(sha), self.lines(ancestor)
        if before is None or own is None or old is None:
            return None
        dropped = before - own - old
        if not dropped:
            return None
        try:
            data = open(os.path.join(ROOT, path), "rb").read()
        except OSError:
            return None
        now = {raw.strip() for raw in data.decode("utf8", "replace").split("\n")}
        missing = sorted(dropped - now)
        if not missing:
            return None
        return {"atMs": int(time.time() * 1000), "path": path, "put": hlc, "origin": origin, "sha256": sha, "base": base, "overHeld": through, "replaced": counted[4], "replacedOrigin": counted[1], "replacedHlc": counted[0],
                "onLive": hashlib.sha256(data).hexdigest() == sha, "lines": missing}

    def reverted(self, path, row, line):
        hlc, origin, _, base, sha = row
        own, head = self.lines(sha), self.lines(base)
        if own is None or head is None:
            return None
        oldest = int(hlc[:13]) - 86400_000
        for at in range(len(line) - 1, max(0, len(line) - 6), -1):
            newer, older = line[at], line[at - 1]
            if newer[1] == origin or int(newer[0][:13]) < oldest:
                continue
            after, before = self.lines(newer[4]), self.lines(older[4])
            if after is None or before is None:
                continue
            gone, back = ((after - before) & head) - own, ((before - after) & own) - head
            if not gone or not back:
                continue
            try:
                data = open(os.path.join(ROOT, path), "rb").read()
            except OSError:
                return None
            now = {raw.strip() for raw in data.decode("utf8", "replace").split("\n")}
            missing = sorted(gone - now)
            if missing and back & now:
                return {"atMs": int(time.time() * 1000), "path": path, "put": hlc, "origin": origin, "sha256": sha, "base": base, "overHeld": [], "reverts": True, "baseOrigin": next((entry[1] for entry in reversed(line) if entry[4] == base), None), "replaced": newer[4], "replacedOrigin": newer[1], "replacedHlc": newer[0],
                        "onLive": hashlib.sha256(data).hexdigest() == sha, "lines": missing}
        return None

    def find(self, rows):
        found = []
        for path, row in rows:
            key = path + "\t" + row[0]
            finding = None if key in self.seen else self.judge(path, row)
            if finding:
                self.seen.add(key)
                found.append(finding)
        return found


def holds(known, now):
    """⏳️ The versions this machine holds, with the moment it takes them by itself: each new one is said once, each one that is close to its moment wakes somebody once."""
    try:
        with open(HOLDS, encoding="utf8") as file:
            rows = json.load(file)["holds"]
    except (OSError, ValueError, KeyError):
        return known, []
    current, urgent = {}, []
    for row in rows:
        key, due = row["path"] + "\t" + row["hlc"], int(row["hlc"][:13]) + HOLD_SECONDS * 1000
        stage = known.get(key)
        text = f"HELD {row['sha256'][:8]} of {row['hlc'].split('-', 2)[2]}, taken by itself at {moment(due)} | {row['path']}"
        if stage is None:
            print(text, flush=True)
            stage = "said"
        if stage == "said" and due - now < WARN_SECONDS * 1000:
            urgent.append("DUE SOON " + text)
            stage = "warned"
        current[key] = stage
    return current, urgent


def grave(finding):
    """🚨️ Whether it wakes somebody: a hub merge lost lines, or the put stands on a held version; every other finding is only logged."""
    return finding["onLive"] and (finding["replacedOrigin"] == "g1-server" or finding.get("baseOrigin") == "g1-server" or bool(finding["overHeld"]))


def show(finding):
    print(f"LOST {len(finding['lines'])} lines | {moment(int(finding['put'][:13]))} {finding['origin']} {finding['sha256'][:8]} replaced {finding['replaced'][:8]} of {finding['replacedOrigin']} ({moment(int(finding['replacedHlc'][:13]))})"
          + (f" | built on held {finding['overHeld'][0][:8]}" if finding["overHeld"] else "") + (" | right base, older content" if finding.get("reverts") else "") + ("" if finding["onLive"] else " | live has a later version") + f"\n   {finding['path']}")
    for line in finding["lines"][:3]:
        print("     - " + line[:170])


def main():
    watch, started = Watch(), time.time()
    rows = watch.read()
    since = (started - number("--hours", 1) * 3600) * 1000
    if "--watch" not in sys.argv:
        found = watch.find([(path, row) for path, row in rows if int(row[0][:13]) >= since])
        for finding in sorted(found, key=lambda row: row["put"]):
            show(finding)
        print(f"{len(found)} findings, {sum(grave(row) for row in found)} grave and still on live, {sum(bool(row['overHeld']) for row in found)} built on a held version, {time.time() - started:.0f} s")
        return 0
    try:
        with open(STATE, encoding="utf8") as file:
            state = json.load(file)
    except (OSError, ValueError):
        state = None
    if state is not None:
        since = min(since, state["atMs"] - 5400_000)
        watch.seen.update(state["seen"])
    kept = dict((state or {}).get("holds", {}))
    recent = {(path, row) for path, row in rows if int(row[0][:13]) >= since}
    if state is None:
        watch.find(recent)
    print(moment(time.time() * 1000), f"watching, {len(watch.seen)} known findings are not repeated, looking back to {moment(since)}", flush=True)
    while time.time() - started < number("--minutes", 600) * 60:
        found = watch.find(recent)
        with open(LOG, "a", encoding="utf8") as log:
            for finding in found:
                log.write(json.dumps(finding, ensure_ascii=False) + "\n")
        now = time.time() * 1000
        kept, urgent = holds(kept, now)
        watch.seen = {key for key in watch.seen if int(key.split("\t")[1][:13]) >= now - 7 * 86400_000}
        with open(STATE + ".new", "w", encoding="utf8") as file:
            json.dump({"version": 1, "atMs": int(now), "seen": sorted(watch.seen), "holds": kept}, file, ensure_ascii=False)
        os.replace(STATE + ".new", STATE)
        serious = [finding for finding in found if grave(finding)]
        for finding in serious:
            show(finding)
        for line in urgent:
            print(line)
        if serious or urgent:
            return 1
        time.sleep(30)
        recent |= set(watch.read())
        recent = {entry for entry in recent if int(entry[1][0][:13]) >= now - 5400_000}
    return 0


sys.exit(main())
