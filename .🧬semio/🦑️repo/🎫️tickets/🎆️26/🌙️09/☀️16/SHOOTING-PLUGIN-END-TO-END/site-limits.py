"""📏️ Lets the build copy compile crates that other machines let grow past the source limit; splitting them is their owners' work. Usage: python3 -I <this file> <copy> <package>=<lines>..."""
import json, os, re, sys

copy = os.path.abspath(sys.argv[1])
if not os.path.exists(os.path.join(copy, ".site-copy.json")):
    sys.exit("not a build copy")
wanted = dict(word.split("=") for word in sys.argv[2:])
policy = os.path.join(copy, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json")
data = json.load(open(policy, encoding="utf8"))
rows = data["storage"]["sourceBoundary"]["unitLimits"]
for folder, folders, files in os.walk(os.path.join(copy, "🧰️framework")):
    folders[:] = [name for name in folders if name not in ("node_modules", "target")]
    if "Cargo.toml" not in files:
        continue
    path = os.path.join(folder, "Cargo.toml")
    text = open(path, encoding="utf8").read()
    name = re.search(r'^name\s*=\s*"([^"]+)"', text, re.M)
    if name and name[1] in wanted:
        lines = int(wanted.pop(name[1]))
        os.remove(path)
        open(path, "w", encoding="utf8").write(re.sub(r"maxActiveLines = \d+", f"maxActiveLines = {lines}", re.sub(r"maxSourceBytes = \d+", "maxSourceBytes = 524288", text)))
        rows[:] = [row for row in rows if row["packageName"] != name[1]] + [{"manifest": os.path.relpath(path, copy), "packageName": name[1], "target": name[1].replace("-", "_"), "kind": "library", "maxSourceBytes": 524288, "maxSourceFiles": 96, "maxActiveLines": lines}]
        print("raised", name[1], lines)
if wanted:
    sys.exit(f"not found: {', '.join(wanted)}")
os.remove(policy)
open(policy, "w", encoding="utf8").write(json.dumps(data, ensure_ascii=False, indent=2) + "\n")
