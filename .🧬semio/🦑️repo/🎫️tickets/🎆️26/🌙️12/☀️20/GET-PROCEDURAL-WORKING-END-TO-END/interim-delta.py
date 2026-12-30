"""📊️ Which crates a set of changed files recompiles, per component: `python3 -I interim-delta.py <tree> <file>...` (read-only)."""
import collections, glob, json, os, re, sys

tree, changed = os.path.abspath(sys.argv[1]), sys.argv[2:]
here = os.path.dirname(os.path.abspath(__file__))
source = open(os.path.join(here, "interim-impact.py"), encoding="utf-8").read().split("results = {}")[0]
source = source.replace("capture, work = os.path.abspath(sys.argv[1]), sys.argv[2]", "capture, work = tree, ''").replace("here = os.path.dirname(os.path.abspath(__file__))", "").replace("graphs = {}", "")
g = {"tree": tree, "here": here, "__name__": "g"}
exec("import collections, glob, json, os, re, sys\n" + source, g)
for label, root in (("procedural", "semio-hub-procedural-component"), ("draw", "semio-s-plugin-flow-draw-component"), ("brep", "semio-s-plugin-flow-brep-component"), ("math", "semio-s-plugin-flow-math-component")):
    members, edges = g["closure"](root)
    owners = collections.defaultdict(set)
    for name in members:
        for file in g["sources"](name):
            owners[os.path.relpath(file, tree)].add(name)
    reverse = collections.defaultdict(set)
    for name, targets in edges.items():
        for target in targets:
            reverse[target].add(name)
    direct = {name for file in changed for name in owners.get(file, ())}
    dirty, queue = set(direct), list(direct)
    while queue:
        for one in reverse[queue.pop()] - dirty:
            dirty.add(one)
            queue.append(one)
    print(f"{label}: {len(members)} crates, {len(direct)} changed, {len(dirty)} recompile: {sorted(name.replace('semio-', '') for name in direct)}")
