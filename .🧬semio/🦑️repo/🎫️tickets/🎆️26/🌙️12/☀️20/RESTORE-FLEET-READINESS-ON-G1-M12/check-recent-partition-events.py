import json
import time
from pathlib import Path

generated = Path(__file__).parent / "🗑️generated"
baseline = json.loads((generated / "pause-0218-journal-winners.json").read_text())
rows = {row["path"]: row["latest"] for row in baseline["rows"] if row["latest"] and row["latest"].get("sha256") != row["preserved"]}
needles = [json.dumps(path, ensure_ascii=ascii).encode() for path in rows for ascii in (True, False)]
since = (baseline["beganMs"] - 5000) / 1000
started = int(time.time() * 1000)
errors = []
changed = []
scanned = 0
files = 0
root = Path("/Volumes/semio-store/v1/origins")
for origin in sorted(root.iterdir()):
    if not origin.is_dir():
        continue
    try:
        segments = sorted((origin / "segments").glob("[0-9]*.jsonl"))
        for segment in segments:
            before = segment.stat()
            if before.st_mtime < since:
                continue
            files += 1
            with segment.open("rb") as stream:
                for line in stream:
                    scanned += len(line)
                    if not any(needle in line for needle in needles):
                        continue
                    try:
                        event = json.loads(line)
                    except (ValueError, UnicodeError):
                        continue
                    path, hlc = event.get("path"), event.get("hlc")
                    if path in rows and isinstance(hlc, str) and hlc > rows[path].get("hlc", ""):
                        rows[path] = event
            after = segment.stat()
            if (before.st_size, before.st_mtime_ns) != (after.st_size, after.st_mtime_ns):
                changed.append(str(segment))
    except OSError as error:
        errors.append({"origin": origin.name, "error": str(error)})
    print(f"checked {origin.name}", flush=True)
result = {"sinceMs": int(since * 1000), "startedMs": started, "endedMs": int(time.time() * 1000), "segmentCount": files, "bytes": scanned, "changedWhileRead": changed, "errors": errors, "latest": rows}
with (generated / "recent-partition-events.json").open("x") as output:
    json.dump(result, output, ensure_ascii=False)
print(json.dumps({"segmentCount": files, "bytes": scanned, "changedWhileRead": len(changed), "errors": len(errors), "heads": {path: event.get("sha256") for path, event in rows.items()}}, ensure_ascii=False), flush=True)
