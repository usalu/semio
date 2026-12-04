"""📐 Verify a long-lived event history against hashlib and sample retained RSS on macOS."""
import hashlib
import json
from pathlib import Path
import statistics
import subprocess
import sys
from time import monotonic

before, after, output = map(Path, sys.argv[1:])
def encode(event):
    return json.dumps(event, separators=(",", ":")).encode()
payload = "sample text " * 16384
previous = ""
size = 0
digest = hashlib.sha256()
for sequence in range(1, 129):
    event = dict(schema="semio.mcp.event/1", sequence=sequence, kind="response.sent", peer="cpu", generation=1, payload=payload)
    if previous:
        event["previous"] = previous
    event["hash"] = ""
    previous = hashlib.sha256(encode(event)).hexdigest()
    event["hash"] = previous
    line = encode(event) + b"\n"
    size += len(line)
    digest.update(line)
expected = f"{size} {digest.hexdigest()}"
samples = []
for binary in (before, after, after, before, before, after):
    start = monotonic()
    with subprocess.Popen([binary], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as child:
        assert child.stdout.readline().strip() == "committed"
        committed = monotonic()
        rss = int(subprocess.check_output(["ps", "-p", str(child.pid), "-o", "rss="]))
        text, _ = child.communicate("\n", timeout=30)
        assert child.returncode == 0 and text.strip() == expected
        samples.append(dict(revision="before" if binary == before else "after", rssKiB=rss,
                            commitMs=round((committed-start)*1000), snapshotAndHashMs=round((monotonic()-committed)*1000)))
output.write_text(json.dumps({"snapshot": expected, "samples": samples}, indent=2))
for name in ("before", "after"):
    print(name, statistics.median(row["rssKiB"] for row in samples if row["revision"] == name), "KiB")
