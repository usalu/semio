from pathlib import Path
import collections, datetime, hashlib, json, re

ticket = Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M18-READINESS")
text = (ticket / "📝️recent-remote-predecessors.md").read_text()
rows = re.findall(r"\| `([^`]+)` \| `([^`]+)` \| `([0-9a-f]{64})` \| ([^|]+) \|", text)
paths = {row[0] for row in rows}
history = collections.defaultdict(list)
errors = []
segments = sorted(Path("/Volumes/semio-store/v1/origins").glob("*/segments/[0-9]*.jsonl"))
for index, file in enumerate(segments, 1):
    try:
        with file.open(encoding="utf8") as stream:
            for number, line in enumerate(stream, 1):
                try:
                    event = json.loads(line)
                except ValueError:
                    errors.append((str(file), number))
                    continue
                if event.get("path") in paths and isinstance(event.get("hlc"), str):
                    history[event["path"]].append(event)
    except (OSError, UnicodeError) as error:
        errors.append((str(file), str(error)))
    if index % 20 == 0:
        print("Read %d of %d segments" % (index, len(segments)), flush=True)
report = ["# Recent Publication Trace", "", "Traced %d recent screening cases through %d retained live-read journal segments. Errors: %d. A later event or a matching historical digest is evidence of recorded history, not proof of causal inclusion or current global winner. Segments may have been compacted or changed during the scan. No files or notices were restored." % (len(rows), len(segments), len(errors)), "", "| Path | Local digest | Earlier remote same digest | Latest retained event | Live digest |", "| --- | --- | --- | --- | --- |"]
for path, local_hlc, prior_sha, _ in rows:
    events = sorted(history[path], key=lambda event: event["hlc"])
    local = next((event for event in events if event["hlc"] == local_hlc), None)
    if local is None:
        report.append("| `%s` | missing local event | unknown | unknown | unknown |" % path)
        continue
    sha = local.get("sha256", "")
    previous = [event["hlc"] for event in events if event["hlc"] < local_hlc and not event["hlc"].endswith("-g1-m18") and event.get("sha256") == sha]
    latest = events[-1]
    try:
        file = Path(path)
        before = file.stat()
        digest = hashlib.sha256(file.read_bytes()).hexdigest()
        after = file.stat()
        live = digest if (before.st_ino, before.st_size, before.st_mtime_ns) == (after.st_ino, after.st_size, after.st_mtime_ns) else "unstable"
    except OSError:
        live = "unreadable or missing"
    report.append("| `%s` | `%s` | `%s` | `%s` (%s) | `%s` |" % (path, sha, previous[-1] if previous else "none retained", latest["hlc"], latest.get("operation", "unknown"), live))
if errors:
    report.extend(["", "Errors:", *["- `%s` — `%s`" % row for row in errors[:50]]])
(ticket / "📝️recent-publication-trace.md").write_text("\n".join(report) + "\n")
print("Traced %d cases; errors %d" % (len(rows), len(errors)), flush=True)
