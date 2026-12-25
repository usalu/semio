"""🧲️ Runs `boot-live.sh imports` and fetches every product file it misses from another machine until none is missing. Usage: fetch-missing.py <origin>"""
import os, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
LOG = os.path.join(HERE, "..", "🗑️generated", "boot-live", "sources.log")
SKIPPED = ("🧪️tests", "🧫️fixtures", "🔮️oracles")

for attempt in range(8):
    print(subprocess.run([os.path.join(HERE, "boot-live.sh"), "imports"], capture_output=True, text=True).stdout[-400:])
    rows = [line[8:].split(" <- ")[0].strip() for line in open(LOG, encoding="utf8") if line.startswith("missing ")]
    wanted = sorted({row for row in rows if not any(part in row for part in SKIPPED) and not os.path.exists(row)})
    if not wanted:
        break
    print("\n".join(wanted))
    print(subprocess.run([sys.executable, "-I", os.path.join(HERE, "fetch-lost.py"), sys.argv[1], *wanted], capture_output=True, text=True).stdout)
