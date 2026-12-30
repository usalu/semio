"""📋️ Prints per row of `assign.json` whether the realistic asset is ready for styling, whether the goofy rendition exists and whether the realistic asset changed since the rendition was accepted: `python3 ready.py`, and `python3 ready.py --accept <slug>...` notes the present state of these styled assets in `accepted.json`. Compared is the document without `provenance`, whose wording no drawing depends on."""
import hashlib, json, pathlib, sys
HERE = pathlib.Path(__file__).parent
K = HERE.parent
S = pathlib.Path(__file__).resolve().parents[8] / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
STORE = HERE / "accepted.json"


def digest(path):
    document = json.loads(path.read_text())
    document.get("asset", document).pop("provenance", None)
    document.pop("provenance", None)
    return hashlib.sha256(json.dumps(document, sort_keys=True).encode()).hexdigest()


accepted = json.loads(STORE.read_text()) if STORE.exists() else {}
groups = {"ready": [], "stale": [], "done": [], "waiting": []}
for row in json.loads((K / "assign.json").read_text()):
    slug, base = row["slug"], S / row["folder"] / row["slug"]
    real, styled, report = base / "🔣️.json", base / "🎭️styles/goofy/🔣️.json", K / "reports" / f"{slug}.md"
    if not (real.exists() and report.exists() and "For the style modellers" in report.read_text()):
        state = "waiting"
    elif not styled.exists():
        state = "ready"
    else:
        if "--accept" in sys.argv and slug in sys.argv:
            accepted[slug] = digest(real)
        state = "done" if accepted.get(slug) == digest(real) else "stale"
    groups[state].append(f"{row['row']}:{slug}")
if "--accept" in sys.argv:
    STORE.write_text(json.dumps(accepted, indent=1, sort_keys=True) + "\n")
for state, rows in groups.items():
    print(state, len(rows), " ".join(rows) if state != "waiting" else "")
