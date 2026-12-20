from pathlib import Path
import json, sys, collections
import ifcopenshell, ifcopenshell.guid
root=Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures')
mask=(1<<64)-1
def h(s,x):
 for b in s.encode(): x=((x^b)*0x100000001b3)&mask
 return x
def mix(v):
 v^=v>>30;v=v*0xbf58476d1ce4e5b9&mask;v^=v>>27;v=v*0x94d049bb133111eb&mask;return v^(v>>31)
def guid(s):
 a=mix(h(s,0xcbf29ce484222325));b=mix(h(s,0x84222325cbf29ce4)^(((a<<17)|(a>>47))&mask));return ifcopenshell.guid.compress(f'{a:016x}{b:016x}')
for folder in (root/'🏗️ifc',root/'🏢️ifc4'):
 for p in sorted(folder.rglob('*.ifc')):
  model=ifcopenshell.open(str(p)); snapshot=p.parent/'📸️snapshot/🔣️.json'; matches=[]
  if snapshot.exists():
   data=json.loads(snapshot.read_text()); ids={k for group,value in data.items() if isinstance(value,dict) and not group.endswith('_types') for k in value}
   for entity in model.by_type('IfcRoot'):
    for key in ids:
     if entity.GlobalId==guid(f'{entity.is_a().upper()}:{key}'):matches.append((entity.is_a(),key))
  print(p, 'snapshot',snapshot.exists(),'matched',len(matches),'classes',dict(collections.Counter(a for a,b in matches)))
