"""📦 Generate and independently inspect exact IFC ZIP member names and bytes."""
import hashlib,json,sys,zipfile
from pathlib import Path
root=Path(__file__).parent
cases=json.loads((root/'ifc-zip-identity-cases.json').read_text(encoding='utf-8'))
out=Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=True)
source=Path(cases['source']).read_bytes()
assert hashlib.sha256(source).hexdigest()==cases['sha256']
if sys.argv[1]=='generate':
 for case in cases['cases']:
  with zipfile.ZipFile(out/(case['id']+'.ifczip'),'w',zipfile.ZIP_DEFLATED) as z:z.writestr(case['name'],source)
elif sys.argv[1]=='verify':
 for case in cases['cases']:
  if case['expected']!='accept':continue
  with zipfile.ZipFile(out/(case['id']+'-export.ifczip')) as z:
   assert z.namelist()==[case['name']],(case,z.namelist())
   assert hashlib.sha256(z.read(case['name'])).hexdigest()==cases['sha256']
else:raise ValueError('generate or verify')
print(json.dumps({'operation':sys.argv[1],'status':'pass'},ensure_ascii=False))
