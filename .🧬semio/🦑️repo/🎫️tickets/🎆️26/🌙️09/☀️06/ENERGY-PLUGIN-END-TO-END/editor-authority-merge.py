"""🔗️ Copies the energy mutation-authority rows of the live repository (argument 1) into a cloned build tree (argument 2)."""
import json
import sys

PATH = "/🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🔣️mutation-authority.json"
live = json.load(open(sys.argv[1] + PATH, encoding="utf-8"))
clone = json.load(open(sys.argv[2] + PATH, encoding="utf-8"))
rows = {k: v for k, v in live["mutationDomainOwners"].items() if "🔋️energy" in k}
clone["mutationDomainOwners"].update(rows)
with open(sys.argv[2] + PATH, "w", encoding="utf-8") as out:
    out.write(json.dumps(clone, ensure_ascii=False, indent=2) + "\n")
print("authority owners", len(rows))
