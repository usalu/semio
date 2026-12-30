"""🧮️ Splits the units of a driver run into those a patch leaves reusable and those it rebuilds: argv = closure graph JSON, patch, units.json."""
import json, re, sys
from collections import Counter

graph, patch, units = json.load(open(sys.argv[1])), open(sys.argv[2], encoding="utf-8", errors="replace").read(), json.load(open(sys.argv[3]))["units"]
changed = {m.group(1).strip().split("\t")[0] for m in re.finditer(r"^(?:\+\+\+ b|--- a)/(.+)$", patch, re.M)}
owners = {manifest for manifest, crate in graph.items() if changed & set(crate["files"])}
reverse = {}
for manifest, crate in graph.items():
    for dependency in crate["deps"]:
        reverse.setdefault(dependency, set()).add(manifest)
dirty, queue = set(owners), list(owners)
while queue:
    for user in reverse.get(queue.pop(), ()):
        if user not in dirty:
            dirty.add(user)
            queue.append(user)
names = {graph[manifest]["name"] for manifest in dirty}
done = [unit for unit in units if unit["exit"] == 0]
stale = [unit for unit in done if unit["package"] in names]
unmapped = sorted(path for path in changed if path.endswith((".rs", "Cargo.toml")) and not any(path in crate["files"] for crate in graph.values()))
print(f"patch files {len(changed)}; closure crates {len(graph)}; crates changed {len(owners)}; crates rebuilt with dependents {len(dirty)}")
print(f"finished units {len(done)}; reusable {len(done) - len(stale)}; to rebuild {len(stale)}")
print("unmapped Rust/manifest paths", len(unmapped))
print("changed crates:", " ".join(sorted(graph[manifest]["name"] for manifest in owners)))
if len(sys.argv) > 4:
    open(sys.argv[4], "w").write("".join(f"{u['package']}\t{u['target']}\t{'rebuild' if u['package'] in names else 'reuse'}\n" for u in done))
