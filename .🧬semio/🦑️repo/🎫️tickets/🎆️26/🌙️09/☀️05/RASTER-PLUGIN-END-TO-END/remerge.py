"""♻️ Carries an owner's resolution over a later live fix: for every file `compose.py` reported stale, the resolution and live
are merged against live as it was when the part was first frozen; the result replaces the resolution."""
import pathlib, re, sys, tempfile, difflib
import land, l2n

base, _ = land.trees("l2n-part1-2026-12-27")
for line in (l2n.LISTS / "compose.txt").read_text(encoding="utf-8").split("\n"):
    if not line.startswith("STALE"):
        continue
    path = line.split(": ", 1)[1]
    resolved = l2n.OUT / "resolved" / path
    live, ancestor = land.read(land.REPO / path), base.get(path)
    if ancestor is None:
        print("NO ANCESTOR", path)
        continue
    moved = sum(1 for entry in difflib.ndiff(ancestor.decode().split("\n"), live.decode().split("\n")) if entry[:1] in "+-")
    with tempfile.TemporaryDirectory() as scratch:
        content, reason = land.merge(path, live, ancestor, resolved.read_bytes(), pathlib.Path(scratch))
    if reason:
        print("CONFLICT", reason, moved, path)
        continue
    resolved.write_bytes(content)
    print("remerged, live moved", moved, "lines:", path.split("🔨️modules/")[-1])
