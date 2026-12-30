#!/usr/bin/python3 -I
"""🧭️ What later commits, today's content and the tickets say about each missing production file."""
import collections, json, os, subprocess, sys

OUT = sys.argv[1]
rows = json.load(open(f"{OUT}/today.json"))

def git(*arguments):
    return subprocess.run(["git", "-c", "core.quotepath=off", *arguments], stdout=subprocess.PIPE, check=True).stdout.decode("utf-8", "replace")

def lines(text): return collections.Counter(line.strip() for line in text.split("\n") if len(line.strip()) >= 12)

def similarity(left, right):
    total = sum(left.values()) + sum(right.values())
    return 2 * sum((left & right).values()) / total if total else 0.0

tickets = {}
for base, folders, names in os.walk(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12"):
    day = base.split("☀️")[1][:2] if "☀️" in base else ""
    if not ("14" <= day <= "20"): continue
    folders[:] = [folder for folder in folders if folder != "🗑️generated"]
    for name in names:
        if name.endswith((".md", "ticket.json")) and os.path.getsize(f"{base}/{name}") < 400_000:
            tickets[f"{base}/{name}"] = open(f"{base}/{name}", encoding="utf-8", errors="replace").read()
for row in rows:
    if row["area"] not in ("production", "config") or not (row["missing"] >= 3 or row["lost"]): continue
    path = row["path"]
    good, lossy = lines(git("cat-file", "blob", row["good"])), lines(git("cat-file", "blob", row["lossy"])) if row["lossy"] else collections.Counter()
    today = lines(open(path, encoding="utf-8", errors="replace").read()) if os.path.exists(path) else None
    later = git("log", "--format=%cd", "--date=format:%m-%d", "95907161be5..HEAD", "--", path).split()
    introduced = git("log", "--format=%cd", "--date=format:%m-%d", "-3", "53df9fd9c7c", "--", path).split()
    owner = "/".join(path.split("/")[-3:])
    words = [owner, *row["lost"][:4]]
    mentions = sorted({ticket.split("🌙️12/")[1] for ticket, text in tickets.items() if any(word in text for word in words)})[:3]
    state = "absent" if today is None else f"good {similarity(today, good):.2f} lossy {similarity(today, lossy):.2f}"
    print(f"{path.replace('🧰️framework/🛍️products/🦑️repo/🔨️modules/', 'M/')}\n    today {state} | later commits {len(later)} | changed before {','.join(introduced)} | lost {','.join(row['lost'][:6])}\n    sample {' ¦ '.join(row['sample'][:2])[:170]}\n    tickets {mentions}")
