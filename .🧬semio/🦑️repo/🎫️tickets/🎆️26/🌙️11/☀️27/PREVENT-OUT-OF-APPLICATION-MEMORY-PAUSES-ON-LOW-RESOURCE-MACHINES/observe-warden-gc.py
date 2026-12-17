"""🔎 Sample the macOS Warden and its collector without starting managed work."""

import argparse
from datetime import datetime, timezone
import json
from pathlib import Path
import subprocess
import time


def process_rows():
    """🧾 Return process identifiers, ancestry and resident memory."""
    result = subprocess.run(
        ["ps", "-axo", "pid=,ppid=,rss=,comm="], check=True, capture_output=True, text=True
    )
    rows = {}
    for line in result.stdout.splitlines():
        columns = line.split(maxsplit=3)
        if len(columns) == 4:
            pid, parent, rss = map(int, columns[:3])
            rows[pid] = {"pid": pid, "ppid": parent, "rssKiB": rss, "process": Path(columns[3]).name}
    return rows


def belongs_to(pid, ancestor, rows):
    """🌿 Resolve a process tree from one process-table snapshot."""
    while pid in rows and pid:
        if pid == ancestor:
            return True
        parent = rows[pid]["ppid"]
        if parent == pid:
            break
        pid = parent
    return False


def main():
    """📊 Record transitions, pressure samples and periodic calm checkpoints."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--seconds", type=float, required=True)
    parser.add_argument("--owner", type=int)
    parser.add_argument("--every-sample", action="store_true")
    args = parser.parse_args()
    if not 0 < args.seconds <= 86400 or args.owner is not None and args.owner <= 0:
        parser.error("Use a positive sample duration of at most 24 hours and a positive owner PID.")
    base = Path.home() / "Library/Caches/semio/host-capacity/warden"
    deadline = time.monotonic() + args.seconds
    last_key, last_checkpoint = None, float("-inf")
    while time.monotonic() < deadline:
        try:
            state = json.loads((base / "state.json").read_text())
            disk = json.loads((base / "disk-watermark.json").read_text())
            collector = disk.get("gc") or {}
            collector_pid = collector.get("pid")
            level = state.get("level")
            key = level, collector.get("state"), collector_pid
            now = time.monotonic()
            if args.every_sample or key != last_key or level != "calm" or now - last_checkpoint >= 60:
                rows = process_rows()
                if args.owner is not None and args.owner not in rows:
                    return
                sample = {"at": datetime.now(timezone.utc).isoformat(), "level": level, "host": state.get("host"),
                          "counters": state.get("counters"), "collector": collector, "last": disk.get("last")}
                if collector_pid is not None:
                    sample["collectorTree"] = [row for pid, row in rows.items() if belongs_to(pid, collector_pid, rows)]
                if level != "calm":
                    sample["topProcesses"] = sorted(rows.values(), key=lambda row: row["rssKiB"], reverse=True)[:12]
                print(json.dumps(sample), flush=True)
                last_key, last_checkpoint = key, now
        except (OSError, ValueError, subprocess.SubprocessError) as error:
            print(json.dumps({"error": type(error).__name__}), flush=True)
        remaining = deadline - time.monotonic()
        if remaining > 0:
            time.sleep(min(2, remaining))


if __name__ == "__main__":
    main()
