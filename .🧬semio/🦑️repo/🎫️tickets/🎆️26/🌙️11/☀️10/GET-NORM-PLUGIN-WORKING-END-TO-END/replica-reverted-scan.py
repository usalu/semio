"""⏪️ Lists live files that hold an older version of their path which another origin published over newer content, from the published events of the store. Reads only.
usage: python3 -I -B replica-reverted-scan.py <writer origin> <result .json> <window start in replica ms> <history start in replica ms>"""
import collections, hashlib, json, os, pathlib, re, sys

ROOT = next(p for p in pathlib.Path(__file__).resolve().parents if (p / "CLAUDE.md").is_file())
STORE = pathlib.Path("/Volumes/semio-store/v1")
STAMP = re.compile(rb'"hlc":"(\d+)-')
NAMED = re.compile(rb'"path":("(?:[^"\\]|\\.)*")')


def lines(origin, since):
    """📜️ Event lines of one origin from `since` on, newest segment first."""
    for segment in sorted((STORE / "origins" / origin / "segments").glob("*.jsonl"), reverse=True):
        data = segment.read_bytes()
        first = STAMP.search(data)
        yield from data.split(b"\n")
        if first and int(first.group(1)) < since:
            return


def wanted(line, since, paths=None):
    """🎯️ The event of one line when it is in the window and names a wanted path."""
    stamp, named = STAMP.search(line), NAMED.search(line)
    if not stamp or not named or int(stamp.group(1)) < since or paths is not None and named.group(1) not in paths:
        return None
    try:
        return json.loads(line), named.group(1)
    except ValueError:
        return None


def main():
    """📝️ Collects the writer's puts, then every origin's history of those paths, and compares with live."""
    writer, target = sys.argv[1], pathlib.Path(sys.argv[2])
    window, start = int(sys.argv[3]), int(sys.argv[4])
    written, keys = [], set()
    for line in lines(writer, window):
        found = wanted(line, window)
        if found and found[0].get("operation") == "put":
            written.append(found[0])
            keys.add(found[1])
    print(writer, len(written), "puts on", len(keys), "paths", file=sys.stderr, flush=True)
    history = collections.defaultdict(list)
    for origin in sorted(os.listdir(STORE / "origins")):
        count = 0
        for line in lines(origin, start):
            found = wanted(line, start, keys)
            if found:
                event = found[0]
                history[event["path"]].append((event["hlc"], origin, event.get("sha256")))
                count += 1
        print(origin, count, file=sys.stderr, flush=True)
    for versions in history.values():
        versions.sort()
    latest = {}
    for event in sorted(written, key=lambda e: e["hlc"]):
        versions = history[event["path"]]
        before = [v for v in versions if v[0] < event["hlc"]]
        same = [i for i, v in enumerate(before) if v[2] == event["sha256"]]
        newer = [v for v in before[same[-1] + 1 :] if v[2] != event["sha256"]] if same else []
        if newer:
            latest[event["path"]] = {"put": event["hlc"], "sha": event["sha256"], "first": before[same[0]][:2], "lastSame": before[same[-1]][:2], "over": before[-1], "base": event.get("base")}
        else:
            latest.pop(event["path"], None)
    result = collections.defaultdict(list)
    for name, row in latest.items():
        path = ROOT / name
        live = hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else None
        after = [v for v in history[name] if v[0] > row["put"]]
        row |= {"path": name, "live": live, "after": [v[:2] for v in after[-3:]]}
        result["reverted" if live == row["sha"] else "gone" if live is None else "changedSince"].append(row)
    target.write_text(json.dumps({"puts": len(written), "paths": len(keys), "old": len(latest), **result}, ensure_ascii=False, indent=1), encoding="utf-8")
    print({k: len(v) for k, v in result.items()}, file=sys.stderr)


main()
