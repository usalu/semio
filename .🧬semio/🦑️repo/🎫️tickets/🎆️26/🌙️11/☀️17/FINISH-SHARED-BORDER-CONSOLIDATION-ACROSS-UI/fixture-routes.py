from pathlib import Path
import subprocess,re,json
source="✏️s/🔌️plugins"
def files(pattern):
 return [Path(p)for p in subprocess.check_output(['rg','-l',pattern,'-g','*.rs',source],text=True).splitlines()]
def scope(p):
 return p.parts[:p.parts.index("✏️editor")+1] if "✏️editor" in p.parts else p.parts[:9]
app=r'(?:\.(?:app_command|mutation_command|view_command|shell_command)|\bCommandDefinition::(?:new|bounded_catalog))\(\s*"([^"]+)"'
window=r'(?:\.(?:mutation|view_action|shell_action)|\bActionDefinition::(?:new|bounded_catalog))\(\s*"([^"]+)"'
commands={}
actions={}
for p in files(r'\.(app_command|mutation_command|view_command|shell_command|view_action|shell_action|mutation)\(|(Command|Action)Definition::'):
 if '🧪️tests' in p.parts:continue
 source_text=p.read_text()
 commands.setdefault(scope(p),set()).update(re.findall(app,source_text))
 actions.setdefault(scope(p),set()).update(re.findall(window,source_text))
found=[]
for p in files(r'dispatch_fixture_(action|app_command)|\b(act|act_in_view|app_edit|command)\('):
 s=p.read_text()
 for m in re.finditer(r'\b(dispatch_fixture_action|act|act_in_view|dispatch_fixture_app_command|app_edit|command)\s*\(\s*[^,()]+,\s*"([^"]+)"',s):
  wrong=commands if m[1] in ('act','act_in_view','dispatch_fixture_action') else actions
  if m[2] in wrong.get(scope(p),set()):
   found.append([str(p),s[:m.start()].count("\n")+1,m[2]])
print(json.dumps(found,ensure_ascii=False))
if found:raise SystemExit(1)

import sqlite3
db=sqlite3.connect(":memory:")
fixture=json.loads(Path(__file__).with_suffix(".json").read_text())
fixture["cad"]=json.loads(Path("✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🪟️verb-ownership/🔣️.json").read_text())
for name,path in {'cad': '✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧭️app-manifest/🦀️.rs', 'lowpoly': '✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️manifest/🦀️.rs'}.items():
 source=Path(path).read_text()
 db.execute("create table declared(id text primary key,scope text)")
 for scope,pattern in (("app",app),("window",window)):
  db.executemany("insert into declared values(?,?)",[(key,scope)for key in set(re.findall(pattern,source))])
 for kind,keys in fixture[name].items():
  for key in keys:assert db.execute("select scope from declared where id=?",(key,)).fetchone()==(kind,), (name,key,kind)
 db.execute("drop table declared")

mounted=Path('✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted')
declared_commands=set(re.findall(app, (mounted.parents[1]/"📋️manifest/🦀️.rs").read_text()))
for name in ["workflows","import","cancellation","snapshot"]:
 data=json.loads((mounted/(name+".json")).read_text())
 assert "action" not in data,name
 keys=data.get("commands") or [data["command"]]
 assert set(keys)<=declared_commands,name
 if name!="workflows":
  code=(mounted/(name+".rs")).read_text()
  assert "dispatch_fixture_app_command(" in code,name
sequence=(mounted/"sequences.rs").read_text()
assert not set(re.findall(r'\brun\(\s*[^,]+,\s*"([^"]+)"',sequence))&declared_commands
effects=(mounted/"effects.rs").read_text()
assert "settle_registered_typed_operation(" in effects and "Instant::now" not in effects

manifest=(mounted.parents[1]/"📋️manifest/🦀️.rs").read_text()
for kind,pattern in (("Tool",r'\.tool_simple\("([^"]+)"'),("Utility",r'lowpoly_utility\("([^"]+)"')):
 ids=set(re.findall(r"Armed::"+kind+r'\("([^"]+)"',sequence))
 assert ids and ids<=set(re.findall(pattern,manifest)),(kind,ids)
cancellation=(mounted/"cancellation.rs").read_text()
assert "settle_registered_typed_operation(" in cancellation and "fixture_renew_turn(" in cancellation and "Instant::now" not in cancellation
