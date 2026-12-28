"""🫙️ Independent model of the unknown entries of a cache root: a wholly empty folder tree that is old and holds no mount point goes, everything else stays and is named, marked when it holds a valid CACHEDIR.TAG."""
import json, sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
removed, named, marked = [], [], []
for row in fixture["entries"]:
    top = (row["folders"] or row["files"])[0].split("/")[0]
    empty = bool(row["folders"]) and not row["files"] and not row["links"]
    if empty and not row["young"] and not row["mounted"] and fixture["ageDays"] > fixture["limitDays"]:
        removed.append(top)
        continue
    named.append(top)
    if row.get("tag", "").startswith("Signature: 8a477f597d28d172789f06886806bc55"):
        marked.append(top)
short = [not any(part.startswith(".") for folder in row["folders"] for part in folder.split("/")) for row in fixture["shortRoot"]]
print(json.dumps({"removed": sorted(removed), "named": sorted(named), "marked": sorted(marked), "shortRoot": short}))
