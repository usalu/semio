#!/usr/bin/env python3
"""🧩️ Builds the merge of the feature tree into ~/.sbct/live-merge; never writes into the live tree."""
import ctypes, hashlib, os, shutil, subprocess, sys, tempfile, argparse, json, re
from pathlib import Path

HOME = Path.home()
LIVE = HOME / "Documents/semio"
NEXT = HOME / ".sbct/next"
OUT = HOME / ".sbct/live-merge"
RESOLVED = HOME / ".sbct/live-merge-resolved"
ANCESTORS = ["git:bcf017ebf0b", "git:efdf149e663", str(HOME / ".frz/features1223-base")]
ADOPTED = [HOME / ".frz/ccx", HOME / ".frz/ccy", HOME / ".sbct/ccy", HOME / ".frz/bim-1223e", HOME / ".frz/bim-1223f"]
ROOTS = ["✏️s/🔌️plugins/🏙️bim", "🌎️hub/🧩️compositions/🏙️bim"]
SKIP = {"node_modules", ".cache", "target", "🗑️generated", ".git", "__pycache__"}

def walk(root, top):
    found = set()
    for folder, folders, files in os.walk(root / top):
        folders[:] = [name for name in folders if name not in SKIP]
        found.update(os.path.relpath(os.path.join(folder, name), root) for name in files if not os.path.islink(os.path.join(folder, name)) and name != ".DS_Store")
    return found

def read(path):
    try:
        return path.read_bytes()
    except OSError:
        return None

def blobs(commit, paths):
    request = "".join(f"{commit}:{path}\n" for path in paths).encode()
    reply = subprocess.run(["git", "-C", str(LIVE), "cat-file", "--batch"], input=request, capture_output=True, check=True, env={**os.environ, "GIT_OPTIONAL_LOCKS": "0"}).stdout
    result, at = {}, 0
    for path in paths:
        end = reply.index(b"\n", at)
        header, at = reply[at:end], end + 1
        if header.endswith((b" missing", b" ambiguous")):
            continue
        size = int(header.rsplit(b" ", 1)[1])
        result[path] = reply[at:at + size]
        at += size + 1
    return result

def merge(live, base, theirs):
    with tempfile.TemporaryDirectory() as folder:
        for name, data in (("live", live), ("base", base), ("next", theirs)):
            Path(folder, name).write_bytes(data)
        done = subprocess.run(["git", "merge-file", "-p", "-L", "live", "-L", "base", "-L", "next", "live", "base", "next"], cwd=folder, capture_output=True)
        if done.returncode < 0 or done.returncode > 127:
            return None, 10 ** 6
        return done.stdout, done.returncode

def place(source, relative):
    target = OUT / relative
    target.parent.mkdir(parents=True, exist_ok=True)
    if target.exists():
        target.unlink()
    if isinstance(source, bytes):
        target.write_bytes(source)
    elif ctypes.CDLL(None, use_errno=True).clonefile(os.fsencode(source), os.fsencode(target), 0) != 0:
        shutil.copy2(source, target)

def digest(data):
    return "-" if data is None else hashlib.sha256(data).hexdigest()[:16]

def lost_lines(base, live, result):
    before, after = set(base.splitlines()), set(result.splitlines())
    return [line for line in live.splitlines() if line.strip() and len(line.strip()) > 8 and line not in before and line not in after]

def main():
    options = argparse.ArgumentParser(description=__doc__)
    options.add_argument("--report", action="store_true", help="list counts, conflicts and live lines absent from the result")
    options.add_argument("--extra", type=Path, default=Path(__file__).with_name("converge-live-1228-framework.txt"), help="lines 'relative-path' of files outside BIM to merge too")
    arguments = options.parse_args()
    paths = set()
    for root in ROOTS:
        paths |= walk(LIVE, root) | walk(NEXT, root)
    extra = [line.strip() for line in arguments.extra.read_text().splitlines() if line.strip() and not line.startswith("#")] if arguments.extra.exists() else []
    paths = sorted(paths | set(extra))
    history = [blobs(item[4:], paths) if item.startswith("git:") else {path: data for path in paths if (data := read(Path(item) / path)) is not None} for item in ANCESTORS]
    if OUT.exists():
        shutil.rmtree(OUT)
    OUT.mkdir(parents=True)
    rows, deleted, lost = [], [], []
    for path in paths:
        live, theirs = read(LIVE / path), read(NEXT / path)
        bases = [known.get(path) for known in history]
        base = next((item for item in bases if item is not None), None)
        note, result, kind = "", None, None
        if live == theirs:
            kind, result = "identical", live
        elif live is None:
            if base is None:
                kind, result = "only-next", theirs
            elif theirs in bases:
                kind = "live-deleted"
            else:
                kind, result, note = "conflict", theirs, "live deleted, next changed"
        elif theirs is None:
            if base is None:
                kind, result = "only-live-new", live
            elif live in bases:
                kind = "next-deleted"
            else:
                kind, result, note = "conflict", live, "next deleted, live changed"
        elif live in bases:
            kind, result = "take-next", theirs
        elif theirs in bases:
            kind, result = "take-live", live
        elif any(read(tree / path) == live for tree in ADOPTED):
            kind, result, note = "take-next-adopted", theirs, "live equals a predecessor of next"
        elif base is not None and any((held := read(tree / path)) is not None and merge(held, base, live) == (held, 0) for tree in ADOPTED[:3]):
            kind, result, note = "take-next-absorbed", theirs, "live's changes are already in a predecessor of next"
        else:
            tries = [(merge(live, item, theirs), item) for item in bases if item is not None] or [(merge(live, b"", theirs), b"")]
            (result, count), base = min(tries, key=lambda item: item[0][1])
            kind = "merged" if count == 0 else "conflict"
            note = "" if count == 0 else f"{count} hunks"
            if result is None:
                result, note = live, "binary"
            if count == 0:
                lost.extend((path, line.decode("utf-8", "replace")) for line in lost_lines(base, live, result))
        kept = RESOLVED / path
        stamp = RESOLVED / (path + ".inputs")
        if kept.is_file():
            if stamp.is_file() and stamp.read_text().split() == [digest(live), digest(theirs)]:
                kind, result, note = "resolved", kept.read_bytes(), note or "hand resolution"
            else:
                kind, note = "conflict", "resolution is stale: live or next changed"
        dropped = Path(f"{kept}.drop")
        if dropped.is_file() and dropped.read_text().split() == [digest(live)]:
            kind, result, note = "next-deleted", None, "dropped by resolution: the law that read it is superseded"
        if result is None:
            if kind in ("next-deleted",):
                deleted.append(path)
        elif result == theirs and kind not in ("resolved",):
            place(NEXT / path, path)
        elif result == live and kind not in ("resolved",):
            place(LIVE / path, path)
        else:
            place(result, path)
        rows.append((kind, path, digest(live), digest(theirs), digest(result), note))
    (OUT / "_MANIFEST.tsv").write_text("".join("\t".join(row) + "\n" for row in rows))
    (OUT / "_DELETE.txt").write_text("".join(path + "\n" for path in deleted))
    counts = {}
    for row in rows:
        counts[row[0]] = counts.get(row[0], 0) + 1
    print(json.dumps(counts, ensure_ascii=False))
    if arguments.report:
        for kind, path, *_, note in rows:
            if kind in ("conflict", "resolved", "next-deleted", "only-live-new", "take-live", "take-next-adopted", "take-next-absorbed", "merged"):
                print(f"{kind}\t{path}\t{note}")
        print(f"## live lines absent from clean merges: {len(lost)}")
        for path, line in lost:
            print(f"{path}\t{line.strip()[:160]}")

if __name__ == "__main__":
    main()
