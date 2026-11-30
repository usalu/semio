"""Sets `styles` of every manifest entry: realistic plus every style whose rendition file exists at <category>/<asset>/🎭️styles/<style>/🔣️.json. Idempotent; run again after modelling agents add renditions."""
import json, pathlib, sys
S = pathlib.Path(sys.argv[1])
path = S / "🗂️catalog" / "🔣️.json"
IDS = ["realistic", "goofy", "aquarell", "manga", "futuristic", "retro"]
manifest = json.loads(path.read_text(encoding="utf8"))
folders = {c["id"]: c["folder"] for c in manifest["categories"]}
entries, changed = [], 0
for entry in manifest["entries"]:
    base = S / "🗂️catalog" / folders[entry["category"]] / entry["id"] / "🎭️styles"
    found = [i for i in IDS[1:] if (base / i / "🔣️.json").is_file()]
    styles = ["realistic", *found]
    ordered = {}
    for key, value in entry.items():
        if key == "styles":
            continue
        ordered[key] = value
        if key == "category":
            ordered["styles"] = styles
    changed += entry.get("styles") != styles
    entries.append(ordered)
manifest["entries"] = entries
text = json.dumps(manifest, indent=2, ensure_ascii=False) + "\n"
tmp = path.with_suffix(".tmp")
tmp.write_text(text, encoding="utf8")
tmp.replace(path)
print(f"entries {len(entries)}, changed {changed}, with renditions {sum(len(e['styles']) > 1 for e in entries)}")
