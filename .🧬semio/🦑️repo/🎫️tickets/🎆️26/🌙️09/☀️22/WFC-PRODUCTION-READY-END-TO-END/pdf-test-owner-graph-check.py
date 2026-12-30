from pathlib import Path
from collections import deque
import json, sqlite3, sys, tomllib
root=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf")
m=root/"📦️packages/🦀️rust/Cargo.toml"
v=tomllib.loads(m.read_text()); facade=(root/"🦀️.rs").read_text()
names={"semio_s_artifact_stdio_pdf_tests","semio_s_artifact_stdio_pdf_tests_2"}
for name in names:
 key=name.replace("_","-"); assert key in v["dependencies"] and key in v["dev-dependencies"]
 assert "pub use "+name+"::" in facade
graph=json.loads(Path(sys.argv[1]).read_text()); units=graph["units"]
roots=[i for i in graph["roots"] if units[i]["target"]["name"]=="semio_hub_wfc_component"];assert len(roots)==1
root_id=roots[0];edges=[(i,d["index"]) for i,u in enumerate(units) for d in u["dependencies"]]
cut=[(a,b) for a,b in edges if not(units[a]["target"]["name"]=="semio_s_artifact_stdio_pdf" and units[b]["target"]["name"] in names)]
def bfs(rows):
 adj={}
 for a,b in rows:adj.setdefault(a,[]).append(b)
 seen={root_id};queue=deque([root_id])
 while queue:
  for b in adj.get(queue.popleft(),[]):
   if b not in seen:seen.add(b);queue.append(b)
 return seen
expected=bfs(cut);assert names <= {units[i]["target"]["name"] for i in expected}
db=sqlite3.connect(":memory:");db.execute("create table edge (src integer, dst integer)");db.executemany("insert into edge values (?,?)",cut)
actual={r[0] for r in db.execute("with recursive walk(id) as (select ? union select dst from edge join walk on src=walk.id) select id from walk",(root_id,))};assert actual==expected
print(json.dumps({"originalUnits":len(bfs(edges)),"cutUnits":len(actual),"cutPdfUnits":sum(units[i]["target"]["name"].startswith("semio_s_artifact_stdio_pdf") for i in actual),"bothTestOwnersStillReachable":True}))
