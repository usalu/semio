"""📋️ State of all rows for retro: `python3 ready.py` prints it; `ready.py wait N SECONDS` returns once N unassigned assets are ready; `ready.py assign SLUG...` marks rows as handed out; `ready.py accept SLUG...` records the hash of the realistic file that was reviewed, without its provenance notes (publish.ts rewrites the file on every run, so its time says nothing)."""
import hashlib, json, pathlib, sys, time
K = pathlib.Path(__file__).parent.parent
S = pathlib.Path(__file__).resolve().parents[8] / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
BOOK = pathlib.Path(__file__).parent / "book.json"
book = json.loads(BOOK.read_text()) if BOOK.exists() else {"assigned": [], "accepted": {}}
ORDER = "reclaimed-washbasin used-picket-playground-fence used-gasketed-plate-exchanger reclaimed-roof-window reclaimed-facade-element used-french-horn used-kids-bicycle used-park-pavilion used-ebike-charging-pillar used-rocking-horse used-chain-post-fence reclaimed-raised-floor-panels used-compost-bins used-pergola used-raised-garden-bed reclaimed-steel-window reclaimed-cast-iron-bathtub reclaimed-fire-door reclaimed-stone-cladding-slabs used-ironing-board".split()
stamp = lambda row: (K / "reports" / f"{row['slug']}.md").stat().st_mtime if (K / "reports" / f"{row['slug']}.md").exists() else 9e12
rows = sorted(json.loads((K / "assign.json").read_text()), key=lambda row: (ORDER.index(row["slug"]), 0) if row["slug"] in ORDER else (99, stamp(row)))
real = lambda row: S / row["folder"] / row["slug"] / "🔣️.json"
def digest(row):
    document = json.loads(real(row).read_text())
    document["asset"].pop("provenance", None)
    return hashlib.sha256(json.dumps(document, sort_keys=True).encode()).hexdigest()[:16]
def states():
    groups = {"ready": [], "assigned": [], "stale": [], "accepted": [], "waiting": []}
    for row in rows:
        slug, report = row["slug"], K / "reports" / f"{row['slug']}.md"
        ready = real(row).exists() and report.exists() and "for the style modellers" in report.read_text().lower()
        state = ("accepted" if book["accepted"][slug] == digest(row) else "stale") if slug in book["accepted"] else "assigned" if slug in book["assigned"] else "ready" if ready else "waiting"
        groups[state].append(f"{row['row']}:{slug}")
    return groups
verb, args = (sys.argv[1] if len(sys.argv) > 1 else "show"), sys.argv[2:]
if verb == "assign":
    book["assigned"] += [slug for slug in args if slug not in book["assigned"]]
if verb == "accept":
    for row in rows:
        if row["slug"] in args: book["accepted"][row["slug"]] = digest(row)
if verb in ("assign", "accept"):
    BOOK.write_text(json.dumps(book, indent=1))
if verb == "wait":
    end = time.time() + float(args[1])
    while len(states()["ready"]) < int(args[0]) and time.time() < end: time.sleep(20)
for state, items in states().items(): print(state, len(items), " ".join(items) if state != "waiting" else "")
