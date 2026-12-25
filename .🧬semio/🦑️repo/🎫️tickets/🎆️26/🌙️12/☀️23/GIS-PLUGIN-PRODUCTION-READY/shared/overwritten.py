"""🕵️ Lists lines of this machine that a copy from another machine replaced and that are still absent from the live file.

Usage: overwritten.py [<hours>] (default 6). Reads `.cache/f/lost`, changes nothing. Merge by hand: keep the live lines and add the missing ones."""
import json, pathlib, sys, time

root = pathlib.Path(__file__).resolve().parents[8]
since = time.time() - float(sys.argv[1] if len(sys.argv) > 1 else 6) * 3600
for entry in sorted((root / ".cache/f/lost").iterdir(), key=lambda path: path.stat().st_mtime):
    note = entry / ".lost.json"
    if entry.stat().st_mtime < since or not note.exists():
        continue
    fact = json.loads(note.read_text())
    if fact["path"].endswith(".lock"):
        continue
    live = root / fact["path"]
    try:
        present = set(live.read_text().split("\n")) if live.exists() else set()
        missing = [line for line in (entry / fact["name"]).read_text().split("\n") if line.strip() and line not in present]
    except UnicodeDecodeError:
        continue
    if missing:
        print(f"{time.strftime('%H:%M', time.localtime(entry.stat().st_mtime))} {fact['origin']} {len(missing)} line(s) {fact['path']}\n    kept in {entry.relative_to(root)}")
        print("\n".join("    > " + line.strip()[:150] for line in missing[:4]))
