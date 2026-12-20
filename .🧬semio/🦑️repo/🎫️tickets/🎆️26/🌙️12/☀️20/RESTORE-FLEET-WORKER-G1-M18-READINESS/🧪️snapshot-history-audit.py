from pathlib import Path
import datetime, json, os, re, time, urllib.parse

ticket = Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M18-READINESS")
rows = re.findall(r"\| `([^`]+)` \| `([0-9a-f]{64})`", (ticket / "📝️held-back-unlocated.md").read_text())
patterns = {}
for path, digest in rows:
    key = json.dumps(path, ensure_ascii=False).encode("utf-8") + b":"
    patterns.setdefault(key, []).append((path, digest))
start = int(datetime.datetime(2026, 12, 20, 8, tzinfo=datetime.timezone.utc).timestamp() * 1000)
end = int(datetime.datetime(2026, 12, 20, 17, tzinfo=datetime.timezone.utc).timestamp() * 1000)
snapshots = []
for file in Path("/Volumes/semio-store/v1/snapshots").glob("*/*.json"):
    try:
        ms = int(file.name[:13])
        if start <= ms < end:
            snapshots.append(file)
    except ValueError:
        pass
found, failures, unstable = [], [], []
for index, file in enumerate(sorted(snapshots), 1):
    seen = set()
    try:
        with file.open("rb") as stream:
            before = os.fstat(stream.fileno())
            carry = b""
            while block := stream.read(4 * 1024 * 1024):
                began = time.monotonic()
                data = carry + block
                for key, targets in patterns.items():
                    at = data.find(key)
                    if at < 0:
                        continue
                    try:
                        value, _ = json.JSONDecoder().raw_decode(data[at + len(key):at + len(key) + 8192].decode("utf8", "ignore"))
                    except ValueError:
                        continue
                    for path, digest in targets:
                        identity = (path, digest)
                        if identity in seen:
                            continue
                        seen.add(identity)
                        found.append((str(file), path, digest, value.get("operation"), value.get("sha256"), value.get("hlc")))
                carry = data[-8192:]
                delay = len(block) / (20 * 1024 * 1024) - (time.monotonic() - began)
                if delay > 0:
                    time.sleep(delay)
            after = os.fstat(stream.fileno())
            if (before.st_ino, before.st_size, before.st_mtime_ns) != (after.st_ino, after.st_size, after.st_mtime_ns):
                unstable.append(str(file))
    except (OSError, UnicodeError) as error:
        failures.append((str(file), str(error)))
    print("Checked %d of %d snapshots; %d path entries found" % (index, len(snapshots), len(found)), flush=True)
matched = [row for row in found if row[2] == row[4]]
report = ["# Historical Snapshot Manifest Audit", "", "Read %d snapshots dated 08:00–17:00 UTC on 2026-12-20 and found %d affected path entries, including %d with the exact recorded digest. Read errors: %d; snapshots changed during read: %d. This checks only this time window and path encoding; snapshots contain metadata rather than payloads. A missing match does not prove loss or absence from other snapshots, stores, or later work." % (len(snapshots), len(found), len(matched), len(failures), len(unstable)), "", "| Snapshot | Path | Recorded digest | Operation | Snapshot digest | Event HLC |", "| --- | --- | --- | --- | --- | --- |"]
for row in found:
    report.append("| `%s` | `%s` | `%s` | `%s` | `%s` | `%s` |" % row)
if failures or unstable:
    report.extend(["", "Read errors or unstable snapshots:", *["- `%s` — `%s`" % row for row in failures], *["- `%s` — changed" % path for path in unstable]])
(ticket / "📝️snapshot-history-audit.md").write_text("\n".join(report) + "\n")
print("Completed: %d entries, %d exact metadata matches, %d errors, %d unstable" % (len(found), len(matched), len(failures), len(unstable)), flush=True)
