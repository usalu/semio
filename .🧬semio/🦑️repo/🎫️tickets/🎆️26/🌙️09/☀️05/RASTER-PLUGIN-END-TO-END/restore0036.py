"""🚒️ Finds what another writer changed in live since 28 December 00:20 where it differs from the release copy
`~/.l/raster/check`, picks for each file the version of ours their file is closest to (the common base) and merges three
ways: base, theirs = live, ours = check. `restore0036.py` previews and writes `🗑️generated/restore0036.json`."""
import collections, datetime, filecmp, json, os, pathlib, subprocess, sys, tempfile, difflib
import land

LIVE, CHECK = land.REPO, pathlib.Path.home() / ".l/raster/check"
SNAPSHOTS = {"sealed-2015": pathlib.Path.home() / ".l/raster/o/3f08/c/3b342e67ed54", "bundle": pathlib.Path.home() / ".l/raster-bundle"}
SINCE = datetime.datetime(2026, 12, 28, 0, 20).timestamp()
SKIP = {"target", "node_modules", ".git", ".cache", "dist", ".🧬semio", "__pycache__", "🗑️generated"}
LOCKS = ("🌎️hub/Cargo.lock", "🧰️framework/Cargo.lock", "Cargo.lock")


def scoped(path):
    if path.endswith("Cargo.lock"):
        return path in LOCKS or "🖨️raster" in path
    return path.startswith("🧰️framework/") or "🖨️raster" in path or "📺️renderer" in path


def changed():
    for top in ("🧰️framework", "✏️s", "🌎️hub"):
        for folder, names, files in os.walk(LIVE / top):
            names[:] = [name for name in names if name not in SKIP]
            for name in files:
                file = os.path.join(folder, name)
                status = os.lstat(file)
                if os.path.islink(file) or max(status.st_mtime, status.st_ctime) < SINCE:
                    continue
                path = os.path.relpath(file, LIVE)
                if scoped(path) and (CHECK / path).is_file() and not filecmp.cmp(file, CHECK / path, shallow=False):
                    yield path, status.st_mtime, status.st_ctime
    for path in LOCKS[2:]:
        if max(os.lstat(LIVE / path).st_mtime, os.lstat(LIVE / path).st_ctime) >= SINCE and not filecmp.cmp(LIVE / path, CHECK / path, shallow=False):
            yield path, os.lstat(LIVE / path).st_mtime, os.lstat(LIVE / path).st_ctime


def versions(path, frozen):
    found = {"check": land.read(CHECK / path)}
    for label, root in SNAPSHOTS.items():
        found[label] = land.read(root / path)
    for label, side in frozen.items():
        found[label] = side.get(path)
    head = subprocess.run(["git", "-C", str(LIVE), "cat-file", "-p", "HEAD:" + path], capture_output=True)
    found["commit"] = head.stdout if head.returncode == 0 else None
    return {label: content for label, content in found.items() if content is not None}


def distance(left, right):
    a, b = collections.Counter(left.split(b"\n")), collections.Counter(right.split(b"\n"))
    return sum((a - b).values()) + sum((b - a).values())


def sides():
    before, after = land.trees("l2n-checked-2026-12-27")
    two_before, two_after = land.trees("candidate2-2026-12-27")
    return {"before-l2n": before, "landed-l2n": after, "before-c2": two_before, "landed-c2": two_after}


def judge(path, frozen, scratch):
    live, ours = land.read(LIVE / path), land.read(CHECK / path)
    found = versions(path, frozen)
    order = sorted(found, key=lambda label: (distance(found[label], live), label != "check"))
    name = order[0]
    base = found[name]
    if base == ours:
        return name, "theirs already holds ours", live
    if path.endswith("Cargo.lock"):
        merged, reason = land.merge(path, live, base, ours, scratch)
    else:
        merged, reason = land.merge(path, live, base, ours, scratch) if live != base else (ours, None)
    if not reason and merged != live:
        reason = land.refusal(path, merged, ours)
    return name, reason or ("nothing of ours is missing" if merged == live else "merge"), None if reason else merged


def main():
    frozen = sides()
    report = []
    with tempfile.TemporaryDirectory() as folder:
        for path, mtime, ctime in sorted(changed(), key=lambda row: row[1]):
            live, ours = land.read(LIVE / path), land.read(CHECK / path)
            name, verdict, merged = judge(path, frozen, pathlib.Path(folder))
            found = versions(path, frozen)
            base = found[name]
            report.append({"path": path, "modified": datetime.datetime.fromtimestamp(mtime).strftime("%T"), "arrived": datetime.datetime.fromtimestamp(ctime).strftime("%T"),
                           "base": name, "verdict": verdict, "theirs": distance(base, live), "ours": distance(base, ours)})
    (land.TICKET / "🗑️generated/restore0036.json").write_text(json.dumps(report, indent=1, ensure_ascii=False), encoding="utf-8")
    print(len(report), "files", dict(collections.Counter(row["verdict"] for row in report)))
    for row in report:
        short = row["path"].replace("🧰️framework/🛍️products/💻️os/🔨️modules/", "OS/").replace("🧰️framework/🔨️modules/", "FW/").replace("✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/", "R/")
        print(row["modified"], row["arrived"], row["base"], f"their {row['theirs']} our {row['ours']}", row["verdict"][:40], short.split("renderer/🧑‍🎨engine/🧱️elements/")[-1][-95:])


if __name__ == "__main__":
    main()
