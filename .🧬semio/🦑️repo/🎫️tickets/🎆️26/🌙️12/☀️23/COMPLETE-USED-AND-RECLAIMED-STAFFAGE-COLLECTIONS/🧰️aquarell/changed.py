"""🔎️ Lists accepted assets whose realistic document changed since the aquarell rendition was reviewed: `python3 changed.py` compares with `reviewed.json`, `python3 changed.py --accept [slug…]` stores the present content of the given (or all handed out) assets as reviewed."""
import hashlib, json, pathlib, sys

HERE = pathlib.Path(__file__).resolve().parent
CATALOG = HERE.parents[7] / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
folders = {row["slug"]: row["folder"] for row in json.loads((HERE.parent / "assign.json").read_text())}
store = HERE / "reviewed.json"
known = json.loads(store.read_text()) if store.exists() else {}
handed = (HERE / "handed.txt").read_text().split()
now = {slug: hashlib.sha256((CATALOG / folders[slug] / slug / "🔣️.json").read_bytes()).hexdigest() for slug in handed}
if "--accept" in sys.argv:
    known |= {slug: now[slug] for slug in (sys.argv[sys.argv.index("--accept") + 1:] or handed)}
    store.write_text(json.dumps(known, indent=1, sort_keys=True) + "\n")
changed = [slug for slug in handed if known.get(slug) != now[slug]]
print("\n".join([*changed, f"{len(changed)} of {len(handed)} changed"]))
