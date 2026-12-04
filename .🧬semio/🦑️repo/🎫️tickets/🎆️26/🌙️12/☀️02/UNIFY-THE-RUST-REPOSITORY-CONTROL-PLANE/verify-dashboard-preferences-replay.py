"""🧪 Compare optimized macOS preference projections over the same bounded journals."""
import hashlib
import json
import os
from pathlib import Path
import re
import statistics
import subprocess
import sys
import tempfile
import time

ticket = Path(__file__).resolve().parent
checkout = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
fixture = checkout / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧫️fixtures/🧭️journeys/🔣️.json"
policy = json.loads(fixture.read_text())["coldPreferences"]
executables = dict(zip(("before", "after"), map(Path, sys.argv[1:]), strict=True))
output = Path(tempfile.mkdtemp(prefix="prefs-profile-", dir=ticket / "🗑️generated"))
root = output / "w"
shared = root / ".🧬semio/🦑️repo/🎛️dashboard/⚙️preferences.jsonl"
local = output / "p.jsonl"
shared.parent.mkdir(parents=True, exist_ok=True)
count = policy["eventsPerJournal"]

for locale, path in (("de", shared), ("en", local)):
    with path.open("wb") as file:
        for index in range(1, count + 1):
            change = {"language": locale} if index == count else {"layout": "tabs"}
            file.write(json.dumps({"version": 1, "revision": index, "change": change}, separators=(",", ":")).encode() + b"\n")
    assert path.stat().st_size <= policy["maximumJournalBytes"]
    print("journal", locale, "bytes", path.stat().st_size)

for label, executable in executables.items():
    print(label, hashlib.sha256(executable.read_bytes()).hexdigest())

env = dict(os.environ)
for variable in ("SEMIO_LANGUAGE", "SEMIO_APPEARANCE", "SEMIO_LOCKED_TERMINOLOGY", "SEMIO_DASHBOARD_RENDERER", "SEMIO_DASHBOARD_LAYOUT", "SEMIO_DASHBOARD_PREFIX"):
    env.pop(variable, None)

samples = {label: [] for label in executables}
for index in range(8):
    order = list(executables) if index % 2 == 0 else list(reversed(executables))
    for label in order:
        command = ["/usr/bin/time", "-l", executables[label], "preferences", "show", "--root", root, "--config", local]
        start = time.monotonic_ns()
        probe = subprocess.run(command, env=env, check=True, capture_output=True, text=True)
        elapsed = (time.monotonic_ns() - start) / 1e6
        value = json.loads(probe.stdout)
        assert (value["language"], value["layout"]) == ("en", "tabs")
        rss = int(re.search(r"(\d+)\s+maximum resident set size", probe.stderr)[1])
        print(label, index, "ms", round(elapsed, 2), "maxRSS bytes", rss)
        if index:
            samples[label].append((elapsed, rss))
for label, rows in samples.items():
    print(label, "median ms", round(statistics.median(row[0] for row in rows), 2),
          "median maxRSS bytes", statistics.median(row[1] for row in rows))
