#!/usr/bin/env python3
"""⚖️ Records the findings in files whose landing-plan row keeps the newer text of others, each file with its own row as the
reason, where the publication history shows that somebody removed those lines on purpose (history.py): a file with a finding
line or a protection that a version without base, or on an older one, dropped is kept apart. python3 accept-bulk.py
[--dry-run]. Run it after a freeze check of the merged tree, on that run's scan reports."""
import json, pathlib, subprocess, sys

import history

ticket = pathlib.Path(__file__).resolve().parent.parent
repository = ticket.parents[6]
plan = {row[4]: row for row in (line.split("\t") for line in (ticket / "live-tree/landing-plan.tsv").read_text().split("\n")) if len(row) == 5}
accepted = json.loads((ticket / "lost-features/accepted.json").read_text())

view = repository / ".cache/live-tree/view"

done, apart = 0, []
for label in ("framework", "s", "hub"):
    report = json.loads((ticket / f"🗑️generated/lost-features/{label}.json").read_text())
    held = accepted.get(label, {})
    files = {name for name, lines in report["lines"].items() if set(lines) - set(held.get("lines", {}).get(name, []))}
    files |= {entry["files"][0] for name, entry in report["names"].items() if name not in held.get("names", {})}
    for name in sorted(files):
        row = plan.get(name)
        if not row or row[0] != "keep":
            continue
        lost, unread = history.blind(name, view)
        found = set(report["lines"].get(name, []))
        blind = [line for line in lost if line in found or history.PROTECTION.search(line)]
        if blind or unread:
            apart.append(f"{name}: {len(blind)} line(s) dropped blind, {unread} text(s) not readable" + (f", first by {lost[blind[0]]}: {blind[0][:120]}" if blind else ""))
            continue
        reason = f"landing-plan.tsv: keep, {row[1]} (live {row[2][:8]}, live-next {row[3][:8]}); no publication without base or on an older one dropped these lines or a protection"
        if "--dry-run" not in sys.argv:
            subprocess.run([sys.executable, str(ticket / "lost-features/accept.py"), label, reason, "--file", name], check=True, capture_output=True)
        done += 1
print(f"{done} files {'would be ' if '--dry-run' in sys.argv else ''}recorded; {len(apart)} kept apart for reading")
for name in apart:
    print("  apart:", name)
