from pathlib import Path
import collections, json, os

ticket = Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M18-READINESS")
origins = Path("/Volumes/semio-store/v1/origins")
cutoff = 1797724800000
local = []
invalid = []
def read_events(file):
    try:
        with file.open(encoding="utf8") as stream:
            for number, line in enumerate(stream, 1):
                try:
                    yield json.loads(line)
                except ValueError:
                    invalid.append((str(file), number))
    except OSError as error:
        invalid.append((str(file), str(error)))
for file in sorted((origins / "g1-m18/segments").glob("[0-9]*.jsonl")):
    for event in read_events(file):
        path, hlc = event.get("path"), event.get("hlc", "")
        if isinstance(path, str) and len(hlc) >= 13 and hlc[:13].isdigit() and int(hlc[:13]) >= cutoff and not path.startswith(".git/") and "RESTORE-FLEET-WORKER-G1-M18-READINESS/" not in path:
            local.append(event)
paths = {event["path"] for event in local}
history = collections.defaultdict(list)
segments = sorted(origins.glob("*/segments/[0-9]*.jsonl"))
for index, file in enumerate(segments, 1):
    for event in read_events(file):
        path = event.get("path")
        if path in paths and isinstance(event.get("hlc"), str):
            history[path].append(event)
    if index % 20 == 0:
        print("Read %d of %d journal segments" % (index, len(segments)), flush=True)
counts = collections.Counter()
flags = []
for path, events in history.items():
    events.sort(key=lambda event: event["hlc"])
    prior = None
    for event in events:
        hlc = event["hlc"]
        if hlc.endswith("-g1-m18") and hlc[:13].isdigit() and int(hlc[:13]) >= cutoff and event.get("operation") == "put":
            if prior is None:
                counts["no retained predecessor"] += 1
            elif prior["hlc"].endswith("-g1-m18"):
                counts["local predecessor"] += 1
            elif prior.get("operation") == "put" and event.get("base") == prior.get("sha256"):
                counts["matches remote predecessor"] += 1
            elif prior.get("operation") == "put" and event.get("sha256") == prior.get("sha256"):
                counts["same remote bytes"] += 1
            else:
                counts["different predecessor"] += 1
                flags.append((path, hlc, str(event.get("base")), prior["hlc"], str(prior.get("operation")), str(prior.get("sha256"))))
        prior = event
report = ["# Local Publication History Check", "", "Read %d retained journal segments and %d g1-m18 events from 2026-12-20 UTC onward outside Git and this ticket, covering %d paths. For local puts, the immediately preceding retained event was classified as follows: %s. Read or parse errors: %d. This is a conservative screening of retained journal ordering, not a reconstruction of every folded winner, transaction, missing segment, causal base, or intent. A different predecessor is a review candidate, not proof of overwrite; no predecessor is not proof of safety." % (len(segments), len(local), len(paths), dict(counts), len(invalid)), "", "| Path | Local HLC | Local base | Retained predecessor HLC | Operation | Digest |", "| --- | --- | --- | --- | --- | --- |"]
for row in flags:
    report.append("| `%s` | `%s` | `%s` | `%s` | `%s` | `%s` |" % row)
if invalid:
    report.extend(["", "Read errors or malformed records:", *["- `%s` — `%s`" % row for row in invalid[:50]]])
(ticket / os.environ.get("SEMIO_AUDIT_REPORT", "📝️publication-history-audit.md")).write_text("\n".join(report) + "\n")
print("Local events %d, paths %d, classifications %s, errors %d" % (len(local), len(paths), dict(counts), len(invalid)), flush=True)
