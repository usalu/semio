"""🔏️ Whether the crates of a carried check were compiled in that run: python3 fleet-checked.py <cargo.log> <crate,…>. Prints each asked crate as checked, reused or missing, the build folder and the counts of all crates; exit 1 unless the build succeeded and every asked crate was checked."""
import json, re, sys

fresh, text = {}, open(sys.argv[1], encoding="utf8", errors="replace").read()
for line in text.splitlines():
    if line.startswith('{"reason":"compiler-artifact"'):
        unit = json.loads(line)
        name = unit["target"]["name"].replace("_", "-")
        fresh[name] = fresh.get(name, True) and unit["fresh"]
lane = re.search(r"lane (p[a-z0-9]+) \((\w+)\)", text)
state = {crate: "missing" if crate not in fresh else "reused" if fresh[crate] else "checked" for crate in sys.argv[2].split(",")}
done = '"reason":"build-finished","success":true' in text
print("build", "succeeded" if done else "failed", "| folder", lane.group(1) + " " + lane.group(2) if lane else "?", "| all crates:", sum(not value for value in fresh.values()), "checked,", sum(fresh.values()), "reused")
for word in ("checked", "reused", "missing"):
    names = [crate for crate, value in state.items() if value == word]
    print(word, len(names), "" if word == "checked" else " ".join(names))
sys.exit(0 if done and set(state.values()) == {"checked"} else 1)
