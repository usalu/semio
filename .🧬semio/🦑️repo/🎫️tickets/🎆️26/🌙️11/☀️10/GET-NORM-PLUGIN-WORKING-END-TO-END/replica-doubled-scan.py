"""🔎️ Lists live Norm files with doubled blocks or names among those another machine published since a moment, from the published events of the store. Reads only.
usage: python3 -I -B replica-doubled-scan.py <events cache .json> [<since local time, 2026-12-22T15:00>]"""
import collections, json, os, pathlib, re, subprocess, sys, time

ROOT = next(p for p in pathlib.Path(__file__).resolve().parents if (p / "CLAUDE.md").is_file())
STORE = pathlib.Path("/Volumes/semio-store/v1")
SCOPE = "✏️s/🔌️plugins/📕️norm/"
LOCAL = "g1-m08"
TEXT = {".rs", ".ts", ".tsx", ".json", ".py", ".graphql", ".proto", ".toml", ".feature", ".md", ".semio", ".sql", ".mjs"}


def clock_offset():
    """🕰️ Milliseconds between the replica clock and this machine's clock."""
    return json.loads((ROOT / ".cache/f/replica-status.json").read_text())["wallMs"] - int((ROOT / ".cache/f/replica-status.json").stat().st_mtime * 1000)


def read_origin(origin, since):
    """📜️ Norm events of one origin, newest segments first, one segment past the window for older contents."""
    segments = sorted((STORE / "origins" / origin / "segments").glob("*.jsonl"), reverse=True)
    events, older = [], 0
    for segment in segments:
        rows = segment.read_bytes().split(b"\n")
        first = None
        for line in rows:
            if not line:
                continue
            try:
                event = json.loads(line)
            except ValueError:
                continue
            first = first or int(event["hlc"].split("-")[0])
            if event.get("path", "").startswith(SCOPE):
                events.append(event)
        if first is not None and first < since:
            older += 1
            if older == 2:
                break
    return events


def events(cache, since):
    """🗂️ All Norm events of all origins, kept in a cache file."""
    if cache.is_file():
        return json.loads(cache.read_text(encoding="utf-8"))
    out = []
    for origin in sorted(os.listdir(STORE / "origins")):
        found = read_origin(origin, since)
        print(origin, len(found), file=sys.stderr, flush=True)
        out += [dict(e, origin=origin) for e in found]
    out.sort(key=lambda e: e["hlc"])
    cache.write_text(json.dumps(out), encoding="utf-8")
    return out


def blob(sha):
    """🧱️ Content of a published blob."""
    try:
        return (STORE / "blobs" / sha[:2] / sha).read_bytes()
    except OSError:
        return None


def siblings(path, text):
    """👯️ Entries of one bracket (arguments, fields, items, list elements) that are identical, with the lines where they start."""
    by_line = path.suffix in (".graphql", ".feature")
    stack, out = [[collections.defaultdict(list), 0, 1]], collections.defaultdict(list)
    line, i, size = 1, 0, len(text)

    def cut(frame, end, at):
        entry = re.sub(r"\s+", " ", re.sub(r"//[^\n]*", "", text[frame[1] : end])).strip(" ,;")
        if len(re.sub(r"[\W_]", "", entry)) >= 16:
            frame[0][entry].append(frame[2])
        frame[1], frame[2] = at, line

    def close(frame):
        for entry, lines in frame[0].items():
            if len(lines) > 1:
                out[entry] += lines

    while i < size:
        char = text[i]
        if char == '"':
            j = i + 1
            while j < size and text[j] != '"' and text[j] != "\n":
                j += 2 if text[j] == "\\" else 1
            i = j + 1
            continue
        if text.startswith("//", i) and path.suffix in (".rs", ".ts", ".proto"):
            j = text.find("\n", i)
            i = size if j < 0 else j
            continue
        if char == "\n":
            line += 1
            if by_line:
                cut(stack[-1], i, i + 1)
            elif not text[stack[-1][1] : i].strip():
                stack[-1][1:] = i + 1, line
        elif char in "{[(":
            stack.append([collections.defaultdict(list), i + 1, line])
        elif char in "}])" and len(stack) > 1:
            cut(stack[-1], i, i + 1)
            close(stack.pop())
            if char == "}" and path.suffix in (".rs", ".proto", ".ts") and not re.match(r"\s*[,;)\].?]", text[i + 1 : i + 40]):
                cut(stack[-1], i + 1, i + 1)
        elif char in ",;" and not by_line:
            cut(stack[-1], i, i + 1)
        i += 1
    cut(stack[0], size, size)
    close(stack[0])
    return out


def duplicate_keys(text):
    """🗝️ Keys that one JSON object holds twice."""
    found = []

    def pairs(items):
        found.extend(k for k, v in collections.Counter(k for k, _ in items).items() if v > 1)
        return dict(items)

    try:
        json.loads(text, object_pairs_hook=pairs)
    except ValueError:
        return ["does not parse"]
    return found


def doubled(path, live, base):
    """🔁️ Identical siblings and JSON keys that live has more often than the base."""
    now, then = siblings(path, live), siblings(path, base)
    hits = [[entry[:140], len(lines), len(then.get(entry, [])), lines[:6]] for entry, lines in now.items() if len(lines) > len(then.get(entry, []))]
    if path.suffix == ".json":
        hits += [[f"key {k}", 2, 0, []] for k in duplicate_keys(live) if k not in duplicate_keys(base)]
    return sorted(hits, key=lambda h: -len(h[0]))


def main():
    """📝️ Scans and prints the list."""
    offset = clock_offset()
    since = int(time.mktime(time.strptime(sys.argv[2] if len(sys.argv) > 2 else "2026-12-22T15:00", "%Y-%m-%dT%H:%M")) * 1000) + offset
    rows = events(pathlib.Path(sys.argv[1]), since)
    by_path, full = collections.defaultdict(list), {}
    for event in rows:
        by_path[event["path"]].append(event)
        if event.get("sha256"):
            full[event["sha256"][: len(event.get("base") or "x" * 16)]] = event["sha256"]
            for width in (12, 16, 20, 24, 32, 64):
                full[event["sha256"][:width]] = event["sha256"]
    candidates = sorted(p for p, es in by_path.items() if any(e["origin"] != LOCAL and e["operation"] == "put" and int(e["hlc"].split("-")[0]) >= since for e in es))
    listed, stats = [], collections.Counter()
    for name in candidates:
        path = ROOT / name
        if not path.is_file() or path.suffix not in TEXT or path.name == "Cargo.lock":
            stats["gone, binary or lock"] += 1
            continue
        inside = [e for e in by_path[name] if int(e["hlc"].split("-")[0]) >= since]
        base, source = None, "none"
        first = inside[0].get("base")
        sha = first if first and len(first) == 64 else full.get(first or "")
        if sha and (content := blob(sha)) is not None:
            base, source = content.decode("utf-8", "replace"), "event base"
        if base is None:
            shown = subprocess.run(["git", "-C", str(ROOT), "show", f"HEAD:{name}"], capture_output=True)
            if not shown.returncode:
                base, source = shown.stdout.decode("utf-8", "replace"), "git HEAD"
        stats[f"base {source}"] += 1
        live = path.read_text(encoding="utf-8", errors="replace")
        hits = doubled(path, live, base or "")
        if hits:
            origins = collections.Counter(e["origin"] for e in inside if e["origin"] != LOCAL)
            listed.append({"path": name, "base": source, "origins": origins, "count": len(hits), "hits": hits[:5]})
    print(json.dumps({"events": len(rows), "candidates": len(candidates), "stats": stats, "listed": listed}, ensure_ascii=False, indent=1))


main()
