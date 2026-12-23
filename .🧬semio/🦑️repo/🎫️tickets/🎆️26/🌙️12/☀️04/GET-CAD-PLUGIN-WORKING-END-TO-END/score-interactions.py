"""📊️ Scores every CAD interaction statechart asset: states, events, display items and copies of one shape."""
import collections, glob, hashlib, json, os, re
ROOT = "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions"
shapes = collections.defaultdict(list)
for path in sorted(glob.glob(ROOT + "/*/🕹️interactions/*.json")):
    spec = json.load(open(path)); states = spec["machine"]["states"]; events = set(); kinds = collections.Counter(); shown = 0
    for state in states:
        events |= {row["event"] for row in state.get("on", [])}
        display = state.get("display") or []
        items = display if isinstance(display, list) else display.get("items", [])
        shown += bool(items)
        kinds.update(str(i.get("kind") or i.get("type")) + (":" + str(i.get("role")) if i.get("role") else "") for i in items if isinstance(i, dict))
    module, name = path.split("/")[-3], os.path.basename(path)
    print(f"{module}|{name}|{os.path.getsize(path)//1024}K|states {len(states)}|shown {shown}|events {len(events)}|guards {len(spec.get('guards', []))}|{dict(kinds.most_common(8))}")
    shapes[hashlib.md5(json.dumps([[s['name'], sorted(r['event'] for r in s.get('on', []))] for s in states]).encode()).hexdigest()[:6]].append(name)
print("SAME STATE GRAPH")
for names in shapes.values():
    if len(names) > 1: print(len(names), names)
