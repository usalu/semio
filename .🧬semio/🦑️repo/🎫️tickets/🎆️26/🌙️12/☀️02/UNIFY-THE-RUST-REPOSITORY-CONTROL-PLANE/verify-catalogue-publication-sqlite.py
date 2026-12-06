"""🧮 Independently replay the neutral dashboard publication cases in SQLite."""
import json, sqlite3, sys
from pathlib import Path
repo = Path(sys.argv[1]).resolve(strict=True) if len(sys.argv)>1 else next(
    p for p in Path(__file__).resolve().parents if (p/"Cargo.toml").is_file())
fixtures = repo / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧫️fixtures/🎮️registry"
contract = json.loads((fixtures/"catalogue-publication.json").read_text())
workspace = json.loads((fixtures/"🏗️workspace.json").read_text())
rows = [(x["path"], json.dumps(x["json"], sort_keys=True, ensure_ascii=False)) for x in workspace["files"] if x["path"].endswith("📋️project.json") and "json" in x]
results=[]
for case in contract["cases"]:
 db=sqlite3.connect(":memory:")
 db.executescript("CREATE TABLE physical(path TEXT PRIMARY KEY, body TEXT); CREATE TABLE pinned(path TEXT PRIMARY KEY, body TEXT);")
 db.executemany("INSERT INTO physical VALUES (?,?)", rows)
 if case["warm"]: db.executemany("INSERT INTO pinned VALUES (?,?)", rows)
 if case["addition"] is not None:
  item=case["addition"];db.execute("INSERT OR REPLACE INTO physical VALUES (?,?)",(item["path"],json.dumps(item["manifest"],sort_keys=True,ensure_ascii=False)))
 known = {row[0]:row[1] for row in db.execute("SELECT path, body FROM pinned")}
 physical = {row[0]:row[1] for row in db.execute("SELECT path, body FROM physical")}
 graph=next(x["json"] for x in workspace["files"] if x["path"].endswith("/canonical.json"))
 graph_roots=[row[0] for row in db.execute("SELECT json_extract(value, ?) FROM json_each(?, ?)",("$.root",json.dumps(graph,ensure_ascii=False),"$.projects"))]
 graph_paths={"📋️project.json" if root=="." else root+"/📋️project.json" for root in graph_roots}
 source_paths=set(known)|graph_paths|{"📋️project.json"}
 sources={path:physical[path] for path in source_paths if path in physical}
 source_changed=not case["warm"] or any(known.get(path)!=value for path,value in sources.items()) or any(path not in sources for path in known)
 discovered=physical.keys()-sources.keys()
 phases=["known"]+(["sources"] if source_changed else [])+["complete"]
 projections=1+int(source_changed)+int(bool(discovered))
 shared=projections==1
 generations=[0]+([1] if source_changed else [])+[int(source_changed)+int(bool(discovered))]
 assert (phases,projections,shared,generations)==(case["phases"],case["projections"],case["shared"],case["generation"]),(case["name"],phases,projections,shared,generations)
 results.append({"case":case["name"],"phases":phases,"projections":projections,"shared":shared})
 db.close()
print(json.dumps(results,ensure_ascii=False))
