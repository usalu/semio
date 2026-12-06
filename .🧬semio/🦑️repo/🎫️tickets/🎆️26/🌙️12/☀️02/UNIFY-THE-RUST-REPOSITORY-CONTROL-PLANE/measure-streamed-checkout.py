"""🌲 Measure full checkout pipe output without retaining it in the observer."""
from pathlib import Path
import hashlib
import json
import re
import subprocess
import time
g = Path(__file__).parent / "🗑️generated"
runs = []
for name in ("inventory-6e3d0c8e1625", "render-c9773fe7a97f"):
    binary = g / "cs" / name / "repo"
    started = time.monotonic()
    command = ["/usr/bin/time", "-l", binary, "--lang=en", "--json", "tree", "monorepo", "--only-folder"]
    with subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
        digest = hashlib.sha256()
        size = 0
        first = None
        while block := child.stdout.read(65536):
            if first is None:
                first = time.monotonic() - started
            digest.update(block)
            size += len(block)
        stats = child.stderr.read()
        assert child.wait(timeout=60) == 0, stats
    runs.append({"subject":name,"bytes":size,"sha256":digest.hexdigest(),"firstBatchSeconds":first,
                 "totalSeconds":time.monotonic()-started,"peakBytes":int(re.search(rb"(\d+)\s+maximum resident set size",stats)[1])})
    print(runs[-1], flush=True)
(g / "routes/streamed-checkout.json").write_text(json.dumps(runs, indent=2))
