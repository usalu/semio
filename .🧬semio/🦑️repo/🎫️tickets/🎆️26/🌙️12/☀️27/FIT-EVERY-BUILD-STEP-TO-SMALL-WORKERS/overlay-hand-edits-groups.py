"""🗂️ Splits the copies that are found nowhere else into made by hand and made by tools, and marks those written inside the overlay after its last refresh (the sync keeps the time of the live file, an edit does not). Reads the index of overlay-hand-edits.py; writes hand-made.tsv beside it."""
import collections, datetime, json, os

out = os.path.expanduser("~/.local/share/semio/overlay-hand-edits-2026-12-29")
rows = {(row["overlay"], row["path"]): row for row in map(json.loads, open(out + "/found-after-refresh.jsonl"))}
index = [line.rstrip("\n").split("\t") for line in open(out + "/index.tsv")]
head = index[0]
alone = [dict(zip(head, line)) for line in index[1:] if line[head.index("found-nowhere-else")] == "YES"]


def refreshed(overlay):
    name = overlay.removesuffix(".real")
    try:
        return json.load(open(os.path.expanduser("~/.l/3f08/") + name + ".sync.json"))["at"] / 1000
    except (OSError, ValueError, KeyError):
        return None


def tool(path):
    return path.endswith((".jsonl", ".log", ".lock")) or "🤖️generated" in path or "🗑️generated" in path or "/target/" in path


shared = collections.Counter((row["path"], row["sha256"]) for row in alone)
hand = [row for row in alone if not tool(row["path"])]
for row in alone:
    at = refreshed(row["overlay"])
    row["written-there"] = at is not None and rows[(row["overlay"], row["path"])]["mtime"] > at + 2
    row["overlays"] = shared[(row["path"], row["sha256"])]
count = lambda group: f"{len(group)} copies, {len({(r['path'], r['sha256']) for r in group})} distinct"
print("nowhere else:", count(alone))
print("made by tools:", count([row for row in alone if tool(row["path"])]))
print("made by hand:", count(hand))
print("  written in the overlay after its refresh:", count([r for r in hand if r["written-there"]]))
print("  keeping an older time than the refresh:", count([r for r in hand if not r["written-there"]]))
print("  of the written-there ones, in one overlay only:", count([r for r in hand if r["written-there"] and r["overlays"] == 1]))
with open(out + "/hand-made.tsv", "w") as table:
    table.write("written-there\toverlays-with-these-bytes\toverlay\tstage\tchanged\tpath\n")
    for row in sorted(hand, key=lambda r: (not r["written-there"], r["overlays"], r["overlay"], r["path"])):
        table.write("\t".join(str(row[key]) for key in ("written-there", "overlays", "overlay", "stage", "changed", "path")) + "\n")
groups = collections.defaultdict(list)
for row in hand:
    if row["written-there"]:
        groups[(row["overlay"], row["stage"])].append(row)
for (overlay, stage), group in sorted(groups.items()):
    print(overlay, stage, len(group), "last", max(row["changed"] for row in group), [row["path"].split("/")[-3:] and "/".join(row["path"].split("/")[-3:]) for row in group[:3]])
