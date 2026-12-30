"""📒️ Which landed raster changes are still in live. `landed-ledger.json` holds per landed file the hash of live when recorded
and the lines the landing added that live then had. `ledger.py` reports, in seconds, files that lost one of those lines since;
`ledger.py add FREEZE…` records the files of landed freezes; `ledger.py pin PATH TEXT…` records single expected texts;
`ledger.py accept PATH` takes a file's present content as the new expectation (after newer work replaced a line); `ledger.py adopt PATH…` records
everything a file holds beyond the last commit."""
import collections, datetime, hashlib, json, os, subprocess, sys
import land

LEDGER = land.TICKET / "landed-ledger.json"


def wanted(content):
    return {line.strip() for line in (content or b"").decode(errors="replace").split("\n") if len(line.strip()) > 20}


def load():
    return json.loads(LEDGER.read_text(encoding="utf-8")) if LEDGER.is_file() else {}


def save(entries):
    LEDGER.write_text(json.dumps(entries, ensure_ascii=False, indent=0, sort_keys=True) + "\n", encoding="utf-8")


def record(entries, path, lines):
    live = land.read(land.REPO / path)
    present = wanted(live)
    kept = sorted((set(entries.get(path, {}).get("lines", [])) | lines) & present)
    entries[path] = {"sha256": live and hashlib.sha256(live).hexdigest(), "lines": kept, "removed": bool(entries.get(path, {}).get("removed")) and live is None}


def add(name):
    before, after = land.trees(name)
    entries = load()
    for path, content in after.items():
        if not path.endswith("Cargo.lock"):
            record(entries, path, wanted(content) - wanted(before.get(path)))
    save(entries)


def check():
    """The findings, one (path, lost lines, modification time) per file that no longer holds what was recorded."""
    found = []
    for path, entry in sorted(load().items()):
        file = land.REPO / path
        live = land.read(file)
        if live is not None and hashlib.sha256(live).hexdigest() == entry["sha256"]:
            continue
        if live is None:
            if entry["sha256"]:
                found.append((path, ["(the file is gone)"], "-"))
            continue
        lost = [line for line in entry["lines"] if line not in wanted(live)]
        if lost:
            found.append((path, lost, datetime.datetime.fromtimestamp(os.lstat(file).st_mtime).strftime("%d %T")))
    return found


def report():
    found = check()
    for path, lost, when in found:
        print(f"LOST {len(lost)} line(s), file of {when}: {path}")
        for line in lost[:3]:
            print("      " + line[:160])
    print(f"ledger: {len(load())} files, {len(found)} no longer hold a landed change")
    return found


if __name__ == "__main__":
    command = sys.argv[1] if len(sys.argv) > 1 else "check"
    if command == "add":
        for name in sys.argv[2:]:
            add(name)
        print(len(load()), "files recorded")
    elif command == "adopt":
        entries = load()
        for path in sys.argv[2:]:
            head = subprocess.run(["git", "-C", str(land.REPO), "cat-file", "-p", "HEAD:" + path], capture_output=True)
            record(entries, path, wanted(land.read(land.REPO / path)) - wanted(head.stdout if head.returncode == 0 else b""))
        save(entries)
        print(len(entries), "files recorded")
    elif command in ("pin", "accept"):
        entries = load()
        if command == "accept":
            entries.pop(sys.argv[2], None)
            record(entries, sys.argv[2], set())
        else:
            record(entries, sys.argv[2], {line.strip() for line in land.read(land.REPO / sys.argv[2]).decode().split("\n") if any(text in line for text in sys.argv[3:])})
        save(entries)
        print(sys.argv[2], len(entries[sys.argv[2]]["lines"]), "lines expected")
    else:
        sys.exit(1 if report() else 0)
