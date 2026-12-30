from pathlib import Path
from collections import deque
import json, sqlite3, sys, tomllib
root=Path(sys.argv[1]) if len(sys.argv)>1 else Path(".")
mode=sys.argv[2] if len(sys.argv)>2 else "check"
fixture=json.loads(Path(__file__).with_name("emitter-leaf-ownership.json").read_text())
graph={}; manifests={}
for path in (root/"🧰️framework").rglob("Cargo.toml"):
 try:
  value=tomllib.loads(path.read_text());name=value["package"]["name"]
 except (KeyError,tomllib.TOMLDecodeError):continue
 if name in graph: raise AssertionError("duplicate package "+name)
 graph[name]=[v.get("package",k) if isinstance(v,dict) else k for k,v in value.get("dependencies",{}).items() if not isinstance(v,dict) or not v.get("optional",False)]
 manifests[name]=value
for row in fixture["owners"]:
 deps=graph[row["package"]]
 if mode=="baseline":assert fixture["forbiddenNormalOwner"] in deps
 else:
  assert fixture["forbiddenNormalOwner"] not in deps, row["package"]+" retains kernel in production"
  assert set(row["leaves"]) <= set(deps), row["package"]+" missing required leaf owner"
  assert fixture["forbiddenNormalOwner"] in manifests[row["package"]].get("dev-dependencies",{}), row["package"]+" fixture kernel dependency is missing"
def walk(edges):
 adj={}
 for a,b in edges:adj.setdefault(a,[]).append(b)
 root="semio-plugin-describe";seen={root};q=deque([root])
 while q:
  for b in adj.get(q.popleft(),[]):
   if b not in seen:seen.add(b);q.append(b)
 return seen
edges=[(a,b) for a,items in graph.items() for b in items]
actual=walk(edges)
missing=sorted(name for name in actual if name.startswith("semio-") and name not in graph)
assert not missing, "unresolved project packages: "+", ".join(missing)
db=sqlite3.connect(":memory:");db.execute("create table edge (src text,dst text)");db.executemany("insert into edge values (?,?)",edges)
independent={row[0] for row in db.execute("with recursive walk(id) as (select ? union select dst from edge join walk on src=walk.id) select id from walk",("semio-plugin-describe",))}
assert actual==independent
if mode=="baseline":assert fixture["forbiddenEmitterDependency"] in actual
else:assert fixture["forbiddenEmitterDependency"] not in actual, "derived replay remains in static emitter closure"
print(json.dumps({"mode":mode,"reachable":len(actual),"derivedReachable":fixture["forbiddenEmitterDependency"] in actual,"independentSqliteMatches":True}))
