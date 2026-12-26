#!/usr/bin/env python3
"""🚦️ Exits 0 when live-next may be written, else 1 with the reason: python3 next-may-write.py [--wait <seconds>] && <the write>. It reads the first line of report-live-tree.md and refuses while the fleet copies or live-next is frozen."""
import re, sys, time
from pathlib import Path

MARK = Path(__file__).resolve().parent / "report-live-tree.md"
until = time.time() + (float(sys.argv[sys.argv.index("--wait") + 1]) if "--wait" in sys.argv else 0)
while True:
    line = MARK.read_text(encoding="utf8").split("\n", 1)[0]
    closed = re.search(r"live-next: (frozen|in use: [^*]*\bcop(y|ies|ying)\b)", line)
    if not closed:
        print("may write:", line[:160])
        sys.exit(0)
    if time.time() >= until:
        print("NOT NOW:", line[:200], file=sys.stderr)
        sys.exit(1)
    time.sleep(5)
