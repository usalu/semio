from pathlib import Path
from difflib import unified_diff
import json,re
T=Path(__file__).parent
base=Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any")
old=Path.home()/".l/3f08/c/9f7756cd74e3"/base
patch=[]
def edit(path, transform):
 source=(base/path).read_text();target=transform(source);assert target!=source,path
 patch.extend(unified_diff(source.splitlines(keepends=True),target.splitlines(keepends=True),fromfile="a/"+str(base/path),tofile="b/"+str(base/path)))
ops=["configure-air-system","set-portable-weather","replace-surface-with-apertures"]
def insert_after(seq, anchor, row):
 assert row not in seq and seq.count(anchor)==1;seq.insert(seq.index(anchor)+1,row)
def oracle(source):
 d=json.loads(source);prior=json.loads((old/"🔮️oracles/🔣️.json").read_text());c=next(x for x in d["mutationCatalogs"] if x["id"]=="energy-model-1-any");pc=next(x for x in prior["mutationCatalogs"] if x["id"]=="energy-model-1-any");m=next(x for x in d["mutationManifests"] if x["artifact"]=="s.energy.model");pm=next(x for x in prior["mutationManifests"] if x["artifact"]=="s.energy.model")
 for op,anchor in zip(ops,["remove-air-loop-terminal-zone","delete-gas-material","set-portable-weather"]):
  insert_after(c["kinds"],anchor,op)
  for table,key,oldtable in [(c["vectors"],"mutationId",pc["vectors"]),(m["mutations"],"id",pm["mutations"])]:
   row=next(x for x in oldtable if x[key]==op); index=next(i for i,x in enumerate(table) if x[key]==anchor); assert not any(x[key]==op for x in table);table.insert(index+1,row)
 return json.dumps(d,ensure_ascii=False,indent=2)+"\n"
edit(Path("🔮️oracles/🔣️.json"),oracle)
def add_lines(s,lines):
 for anchor,line in lines:
  assert s.count(anchor)==1 and line not in s;s=s.replace(anchor,anchor+"\n"+line,1)
 return s
edit(Path("🧬️schema/🧬️mutations/🧪️tests/🔬️fixtures/🗂️directories/🦀️.rs"),lambda s:add_lines(s,[('    ("remove-air-loop-terminal-zone", "🌬️air-loop/🪹️remove-terminal-zone"),','    ("configure-air-system", "🎛️air-system-design/🛠️configure"),'),('    ("delete-gas-material", "🥂️window-layer/💨️delete-gas"),','    ("set-portable-weather", "🔋️model/🌧️set-portable-weather"),'),('    ("set-portable-weather", "🔋️model/🌧️set-portable-weather"),','    ("replace-surface-with-apertures", "🧱️surface/🪟️compound-vertices"),')]))
def kinds(s):
 return add_lines(s,[('    "remove-air-loop-terminal-zone",','    "configure-air-system",'),('    "delete-gas-material",','    "set-portable-weather",'),('    "set-portable-weather",','    "replace-surface-with-apertures",')])
edit(Path("🧬️schema/🧬️mutations/🧪️tests/🔬️fixtures/🏷️kinds/🦀️.rs"),kinds)
# Preserve the existing feature roster while restoring its already-authored missing family kinds in aggregate order.
roster=(base/"🧬️schema/🧬️mutations/🧪️tests/🔬️fixtures/🏷️kinds/🦀️.rs").read_text();roster=kinds(roster);names=re.findall(r'^    "([a-z0-9-]+)",$',roster,re.M)
def feature_kinds(s):
 start=s.index('    "rename-model",');end=s.index("\n];",start);return s[:start]+"\n".join('    "'+name+'",' for name in names)+s[end:]
edit(Path("🧪️tests/🏛️mutate-energy-model-1/🏷️kinds/🦀️.rs"),feature_kinds)
def feature(s):
 rows=[("configure-air-system-installs-design","🎛️air-system-design/🛠️configure","✅️installs"),("configure-air-system-refuses-absent-loop","🎛️air-system-design/🛠️configure","⛔️refuses"),("set-portable-weather-captures","🔋️model/🌧️set-portable-weather","✅️captures"),("set-portable-weather-refuses","🔋️model/🌧️set-portable-weather","⛔️refuses"),("replace-surface-with-apertures-moves-host-and-windows","🧱️surface/🪟️compound-vertices","✅️moves"),("replace-surface-with-apertures-refuses-missing-host","🧱️surface/🪟️compound-vertices","⛔️missing")]
 anchors=["      | remove-air-loop-terminal-zone-refuses-an-unserved | 🌬️air-loop/🪹️remove-terminal-zone | ⛔️refuses |","      | delete-gas-material-refuses | 🥂️window-layer/💨️delete-gas | ⛔️refuses |"]
 additions=[rows[:2],rows[2:]]
 for anchor,group in zip(anchors,additions):
  assert s.count(anchor)==2
  s=s.replace(anchor,anchor+"\n"+"\n".join(f"      | {name} | {folder} | {case} |" for name,folder,case in group))
 return s
edit(Path("🧪️tests/🏛️mutate-energy-model-1/🥒️.feature"),feature)
# Rename only the ten existing neutral fixture files; their bytes are not embedded in this patch.
fixtures=base/"🧪️tests/🧫️fixtures/🧬️mutations";source=fixtures/"🌬️air-system-design/🛠️configure";target=fixtures/"🎛️air-system-design/🛠️configure"
for q in sorted(source.rglob("*.json")):
 dest=target/q.relative_to(source);assert not dest.exists() and len(str(dest.resolve()))<=256
 patch.append(f"diff --git a/{q} b/{dest}\nsimilarity index 100%\nrename from {q}\nrename to {dest}\n")
(T/"mutation-fixture-parity.patch").write_text("".join(patch))
