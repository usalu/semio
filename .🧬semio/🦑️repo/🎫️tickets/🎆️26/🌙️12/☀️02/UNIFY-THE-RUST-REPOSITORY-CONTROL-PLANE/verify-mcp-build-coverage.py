"""🧮 Independently compare MCP build coverage with SQLite."""
from pathlib import Path
import hashlib,json,sqlite3,sys
root=Path.cwd()
base=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
fixture=json.loads((root/base/"🔌️mcp/🧪️tests/🧫️fixtures/build-coverage.json").read_bytes())
def missing(catalogue,policy):
 with sqlite3.connect(":memory:") as db:
  db.executescript("create table operations (ordinal integer, name text, child text); create table decisions (name text, child text);")
  for i,op in enumerate(catalogue["operations"]):
   children=op.get("subcommands",[])
   db.executemany("insert into operations values (?,?,?)",[(i,op["name"],c["name"]) for c in children] if children else [(i,op["name"],"")])
  decisions=[(r["operation"],r.get("subcommand","")) for group in ("tools","excluded") for r in policy.get(group,[])]
  if isinstance(policy.get("fleet"),dict):decisions.append(("fleet","run"))
  db.executemany("insert into decisions values (?,?)",decisions)
  return [name+(" "+child if child else "") for name,child in db.execute("select o.name,o.child from operations o where not exists (select 1 from decisions d where d.name=o.name and d.child in (o.child,\"\")) order by o.ordinal,o.rowid")]
for i,case in enumerate(fixture["cases"]):
 actual=missing(fixture["catalogue"],case["policy"])
 assert actual==case["missing"],(i,actual,case["missing"])
 print(json.dumps({"fixture":i,"missing":actual}),flush=True)
for arg in sys.argv[1:]:
 source=Path(arg).resolve(strict=True)
 cat=source/base/"📚️library/🏗️build/⚙️operations/🔣️catalog.json"
 policy=source/base/"🔌️mcp/🖼️assets/🏗️build-surface.json"
 cb,pb=cat.read_bytes(),policy.read_bytes()
 result=missing(json.loads(cb),json.loads(pb))
 print(json.dumps({"root":str(source),"catalogueSha256":hashlib.sha256(cb).hexdigest(),"policySha256":hashlib.sha256(pb).hexdigest(),"missing":result},ensure_ascii=False),flush=True)
