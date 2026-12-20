from pathlib import Path
import collections, hashlib, json, re
import ifcopenshell, ifcopenshell.guid
base=Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any')
fixtures=base/'🧪️tests/🧫️fixtures'
cases={'🏠️house':'🏗️ifc/🏠️house/📸️snapshot/🔣️.json','🏷️psets':'🏗️ifc/🏷️psets/📸️snapshot/🔣️.json','🔲️ceilings':'🏗️ifc/🔲️ceilings/📸️snapshot/🔣️.json','🪧️notated':'💡️inferences/🪧️annotation-layout/🏠️room/📸️snapshot/🔣️.json','🛝️ramps':'💡️inferences/🛝️ramp-runs/🏞️ramps/📸️snapshot/🔣️.json','🧗️wall-depth':'💡️inferences/🧗️wall-depth/🏠️attic/📸️snapshot/🔣️.json','🏡️example-house':None,'🏢️example-office':None}
mask=(1<<64)-1
def h(s,x):
 for b in s.encode():x=((x^b)*0x100000001b3)&mask
 return x
def mix(v):
 v^=v>>30;v=v*0xbf58476d1ce4e5b9&mask;v^=v>>27;v=v*0x94d049bb133111eb&mask;return v^(v>>31)
def guid(s):
 a=mix(h(s,0xcbf29ce484222325));b=mix(h(s,0x84222325cbf29ce4)^(((a<<17)|(a>>47))&mask));return ifcopenshell.guid.compress(f'{a:016x}{b:016x}')
for folder,source in cases.items():
 p=next((fixtures/'🏢️ifc4'/folder).glob('*.ifc'))
 sp=fixtures/source if source else base/'🖼️assets'/('🏡️house' if folder=='🏡️example-house' else '🏢️office')/'📸️snapshot.json'
 data=json.loads(sp.read_text()); ids={k for group,v in data.items() if isinstance(v,dict) and not group.endswith('_types') for k in v}; zones=set(data.get('zones',{}))
 model=ifcopenshell.open(str(p)); filled={x.RelatingOpeningElement.id() for x in model.by_type('IfcRelFillsElement')}; original=p.read_bytes(); result=original; changed=[]
 for e in model.by_type('IfcRoot'):
  if not (e.is_a('IfcElement') or e.is_a('IfcBuildingStorey') or e.is_a('IfcSpace') or e.is_a('IfcZone') or e.is_a('IfcProxy')):continue
  if e.is_a('IfcOpeningElement') and e.id() in filled:continue
  matches=[key for key in ids if e.GlobalId==guid(e.is_a().upper()+':'+key)]
  if e.is_a('IfcProxy'):matches=[key for key in matches if key in zones]
  if not matches:continue
  assert len(matches)==1
  new=guid('product:'+matches[0]); old=e.GlobalId
  pat=rb'(#'+str(e.id()).encode()+rb'\s*=\s*[A-Z0-9_]+\(\x27)'+re.escape(old.encode())+rb'(\x27)'
  result,count=re.subn(pat,lambda m:m.group(1)+new.encode()+m.group(2),result,count=1);assert count==1
  changed.append((e.id(),e.is_a(),matches[0],old,new))
 assert p.read_bytes()==original
 for _,_,_,old,new in changed: assert new!=old
 checked=ifcopenshell.file.from_string(result.decode())
 for eid,kind,key,old,new in changed:assert checked.by_id(eid).GlobalId==new
 assert sum(1 for _ in model)==sum(1 for _ in checked)
 p.write_bytes(result)
 print(folder,len(changed),dict(collections.Counter(x[1] for x in changed)),hashlib.sha256(result).hexdigest(),flush=True)
