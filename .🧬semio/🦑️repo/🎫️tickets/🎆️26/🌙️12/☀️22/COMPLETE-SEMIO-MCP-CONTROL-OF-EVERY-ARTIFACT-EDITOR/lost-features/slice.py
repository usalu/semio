#!/usr/bin/env python3
"""🔪️ What publications of the named machines inside one time window dropped blind: the lines the version before held and
their base did not (or all lines it held, without a base), still absent from the tree. python3 slice.py "2026-12-23 21:30"
"2026-12-23 22:30" g1-m17 g1-m21; writes 🗑️generated/lost-features/slice.json."""
import datetime, json, sys

import history

start, end = (datetime.datetime.fromisoformat(value).timestamp() * 1000 for value in sys.argv[1:3])
machines = sys.argv[3:]
tree = history.REPOSITORY / ".cache/live-tree/view"
report, looked = {}, 0
for name, rows in history.journal().items():
    publications = sorted(row for row in rows if row[1] == "put")
    for index, (stamp, _, sha, base) in enumerate(publications):
        if index == 0 or base == publications[index - 1][2] or not start <= int(stamp.split("-")[0]) <= end or stamp.split("-", 2)[2] not in machines:
            continue
        looked += 1
        before, new, held = history.blob(publications[index - 1][2]), history.blob(sha), history.blob(base) if base else ""
        if before is None or new is None or held is None:
            report.setdefault(name, {"unread": True})
            continue
        path = tree / name
        now = history.lines_of(path.read_text(errors="replace")) if path.is_file() else set()
        lost = {line for line in history.lines_of(before) - history.lines_of(new) - history.lines_of(held) - now if history.meaningful(line)}
        if lost:
            entry = report.setdefault(name, {"lines": [], "by": []})
            entry["lines"] = sorted(set(entry.get("lines", [])) | lost)
            entry.setdefault("by", []).append(f"{stamp.split('-', 2)[2]} {sha[:6]} on {str(base)[:6]}, the version before {publications[index - 1][2][:6]} by {publications[index - 1][0].split('-', 2)[2]}")
for name, entry in report.items():
    if entry.get("lines"):
        text = (tree / name).read_text(errors="replace") if (tree / name).is_file() else ""
        missing = history.gone_words(entry["lines"], text)
        moved = set(history.elsewhere(missing, name, tree)) if missing else set()
        entry["gone"] = [word for word in missing if word not in moved]
        entry["protective"] = [line for line in entry["lines"] if history.PROTECTION.search(line)]
(history.TICKET / "🗑️generated/lost-features/slice.json").write_text(json.dumps(report, ensure_ascii=False, indent=1))
print(f"{looked} publications on an older base or none; {len(report)} files still lack lines")
for name, entry in sorted(report.items(), key=lambda row: -len(row[1].get("protective", []))):
    print(len(entry.get("lines", [])), len(entry.get("protective", [])), len(entry.get("gone", [])), name.replace("🏅️standards/🔖️1/🪆️subsets/✳️any/", "")[-120:], "|", entry.get("by", ["unread"])[0][:90], "|", " ".join(entry.get("gone", [])[:6]))
