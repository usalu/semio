#!/usr/bin/env python3
"""🧹️ The history check for protective lines over every file the tree takes from publications, one file at a time. Each
result is appended as it comes to 🗑️generated/lost-features/sweep.jsonl, so an interrupted run goes on where it stopped.
Files whose every publication was built on the one before cannot have dropped a line blind and are left out.
python3 sweep.py [--list]. Run it with nice."""
import json, pathlib, sys

import history

tree = history.REPOSITORY / ".cache/live-tree/view"
out = history.TICKET / "🗑️generated/lost-features/sweep.jsonl"
FIRST = ("import", "exchange", "/🚪️io/", "🏪️store", "🌉️mcp", "🗄️document", "delete", "🔌️plugin/⚛️reactor", "📡️spr", "🌎️hub")


def blind_capable(rows):
    publications = sorted(row for row in rows if row[1] == "put")
    return any(later[3] != earlier[2] for earlier, later in zip(publications, publications[1:]))


names = [name for name, rows in history.journal().items() if name.endswith((".rs", ".ts", ".tsx", ".wit", ".json", ".toml")) and "🤖️generated" not in name and blind_capable(rows) and (tree / name).is_file() and (tree / name).stat().st_size <= 2_000_000]
names.sort(key=lambda name: (not any(part in name for part in FIRST), name.endswith((".json", ".toml")), "🧪️" in name or "🧫️" in name, name))
done = {json.loads(line)["file"] for line in out.read_text().split("\n") if line.endswith("}")} if out.exists() else set()
if out.exists() and out.read_text() and not out.read_text().endswith("\n"):
    out.write_text(out.read_text().rsplit("\n", 1)[0] + "\n")
print(f"{len(names)} files can have dropped a line blind, {len(done)} already checked", flush=True)
if "--list" in sys.argv:
    sys.exit()
with out.open("a") as results:
    for name in names:
        if name in done:
            continue
        lost, unread = history.blind(name, tree)
        lost = {line: by for line, by in lost.items() if history.PROTECTION.search(line)}
        entry = {"file": name, "unread": unread}
        if lost:
            text = (tree / name).read_text(errors="replace")
            missing = history.gone_words(lost, text)
            moved = set(history.elsewhere(missing, name, tree)) if missing else set()
            entry |= {"lines": lost, "gone": [word for word in missing if word not in moved]}
        results.write(json.dumps(entry, ensure_ascii=False) + "\n")
        results.flush()
print("sweep complete", flush=True)
