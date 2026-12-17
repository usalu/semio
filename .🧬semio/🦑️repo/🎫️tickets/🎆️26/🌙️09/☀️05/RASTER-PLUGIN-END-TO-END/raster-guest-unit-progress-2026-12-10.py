import collections
import json
from pathlib import Path
for r in ["wRzChax", "wLnqi3Y"]:
 root=Path(".cache/b/r/m/components/runs")/r/"l"
 graph=json.loads((root/"unit-graph-prototype-00-lean.json").read_bytes())
 def key(d, graph_unit):
  place=(d["platform"] if graph_unit else ("wasm32-wasip2" if any("/wasm32-wasip2/" in p for p in d.get("filenames",[])) else None))
  return (d["pkg_id" if graph_unit else "package_id"],tuple(d["target"]["kind"]),d["target"]["name"],place,d["profile"]["opt_level"],tuple(sorted(d["features"])))
 seen=set()
 todo=list(graph["roots"])
 while todo:
  index=todo.pop()
  if index in seen:continue
  seen.add(index)
  todo.extend(d["index"] for d in graph["units"][index]["dependencies"])
 graph_keys=collections.Counter(key(graph["units"][i],True) for i in seen if graph["units"][i]["mode"]=="build")
 artifacts=collections.Counter()
 counts=collections.Counter()
 for l in (root/"cargo-prototype-00-lean.jsonl").open():
  try:j=json.loads(l)
  except json.JSONDecodeError:continue
  counts[j.get("reason")]+=1
  if j.get("reason")=="compiler-artifact":artifacts[key(j,False)]+=1
 pending=graph_keys-artifacts
 extra=artifacts-graph_keys
 print(r,"reachable",len(seen),"build keys",len(graph_keys),sum(graph_keys.values()),"compiler artifacts",sum(artifacts.values()),"pending key counts",len(pending),sum(pending.values()),"extra",len(extra),sum(extra.values()),dict(counts))
 missing_indexes={i for i in seen if graph["units"][i]["mode"]=="build" and key(graph["units"][i],True) in pending}
 ready=[i for i in missing_indexes if not missing_indexes.intersection(d["index"] for d in graph["units"][i]["dependencies"])]
 def name(i):return graph["units"][i]["target"]["name"]
 print("pending among non-artifact dependencies",sorted(name(i) for i in ready)[:24])
 print("root pending",bool(missing_indexes.intersection(graph["roots"])))
 if r=="wLnqi3Y":print("missing crate names",sorted({name(i) for i in missing_indexes})[:90])
