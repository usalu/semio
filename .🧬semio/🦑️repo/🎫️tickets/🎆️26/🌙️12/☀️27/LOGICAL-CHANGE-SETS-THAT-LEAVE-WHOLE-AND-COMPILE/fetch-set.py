#!/usr/bin/env python3
"""🧺️ Fetches what a sent change still lacks on live, read only on the machines: `fetch-set.py <stage> <origin> <sent path>`. It takes the whole set the sender published with that path, follows every relative reference of its files (code, tests and data) to files live does not have, reads those from the sender, compares them on all machines, saves rivals and writes a stage; it lands nothing."""
import base64,glob,hashlib,json,os,re,subprocess,sys,time
from concurrent.futures import ThreadPoolExecutor
__import__('os').environ['SEMIO_REPO_SELF_REINSTALL']='off'
R='/Users/ueli/Documents/semio/';H=os.path.expanduser('~/.local/share/semio/');K=H+'restore-reads/'+time.strftime('%Y-%m-%d')+'/'
stage,origin,sent=[x for x in sys.argv[1:] if x!='--no-compare'][:3];S=H+stage+'/tree/'
MACHINES=['g1-m%02d'%i for i in(1,2,3,5,6,7,8,10,11,12,14,15,16,17,18,20,21,22)]
sha=lambda b:hashlib.sha256(b).hexdigest()
def events():
 for f in sorted(glob.glob(f'/Users/Shared/semio-store/v1/origins/{origin}/segments/*.jsonl'),key=os.path.getmtime)[-3:]:
  for l in open(f,errors='replace'):
   try:yield json.loads(l)
   except ValueError:pass
rows=[e for e in events() if e.get('operation')=='put'];hit=[e for e in rows if e['path']==sent]
if not hit:sys.exit('the sender never published this path in its last segments')
last=hit[-1];key=(last.get('set')or{}).get('id');ms=lambda e:int(e['hlc'].split('-')[0])
members=[e['path'] for e in rows if key and (e.get('set')or{}).get('id')==key] or [e['path'] for e in rows if abs(ms(e)-ms(last))<60000]
print('set of',origin,time.strftime('%H:%M:%S',time.localtime(ms(last)/1000)),len(members),'files');[print('  ','live' if os.path.exists(R+p) else 'NOT LIVE',p[-100:]) for p in members]
REF=re.compile(r'''(?:\bfrom\s*|\bimport\s*\(\s*|\bimport\s+|\brequire\(\s*|new URL\(\s*|import\.meta\.dir(?:name)?\s*,\s*|\bjoin\(\s*here\s*,\s*|#\[path\s*=\s*|include_(?:str|bytes)!\(\s*|"\$ref"\s*:\s*|"\$schema"\s*:\s*|@import\s+)["'`]([^"'`\n#]+)''')
def wanted(path,text):
 for m in REF.finditer(text):
  r=m[1]
  if r.startswith(('http:','https:','node:','bun:','@','/')) or '${' in r or not re.search(r'\.\w+$',r):continue
  if not r.startswith('.') and not path.endswith('.rs') and 'import.meta' not in m[0] and 'here' not in m[0]:continue
  yield os.path.normpath(os.path.join(os.path.dirname(path),r))
def guard(paths,known=set()):
 new=[p for p in paths if p not in known and not os.path.exists('/Users/ueli/Documents/semio/'+p)]
 if new:
  r=subprocess.run(['python3','-I','/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/deleted-before.py',*new],stdout=subprocess.PIPE)
  if r.returncode:sys.exit(print('STOP, deleted before or history not readable:\n'+r.stdout.decode()) or 6)
  known.update(new)
def read(o,paths):
 guard(paths)
 for _ in(1,2):
  try:return json.loads(subprocess.run(['repo','fleet','mesh','call',o,'read','--input='+json.dumps({"paths":paths},ensure_ascii=False),'--json'],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,cwd=R,env={**os.environ,'SEMIO_LANGUAGE':'en'},timeout=55).stdout)['result']['rows']
  except Exception:pass
found,absent,todo={},[],[p for p in dict.fromkeys(members+[sent])];seen=set(todo);missing=[p for p in todo if not os.path.exists(R+p)]
while todo or missing:
 for p in todo:
  b=found.get(p) or (open(R+p,'rb').read() if os.path.isfile(R+p) else b'')
  for q in wanted(p,b.decode('utf8','replace')):
   if q not in seen and not q.startswith('..') and not os.path.exists(R+q):seen.add(q);missing.append(q)
 todo=[]
 if missing:
  got=read(origin,missing[:40])
  if got is None:sys.exit(origin+' does not answer')
  for p,z in zip(missing[:40],got):
   if z.get('base64') is not None:found[p]=base64.b64decode(z['base64']);todo.append(p)
   else:absent.append((p,z.get('error')or'missing'))
  missing=missing[40:]
for p,b in found.items():os.makedirs(os.path.dirname(S+p),exist_ok=True);open(S+p,'wb').write(b)
for p,w in absent:print('NOT THERE EITHER',w,p[-110:])
if not found:sys.exit('nothing to fetch')
json.dump({"version":1,"id":stage,"lane":"agent","title":f'New files by {origin} that live already needs',"bases":{p:None for p in found},"deletes":[]},open(H+stage+'/stage.json','w'),ensure_ascii=False,indent=1)
if '--no-compare' in sys.argv:[print('FETCHED',sha(b)[:8],p[-100:]) for p,b in found.items()];sys.exit(0)
paths=list(found);rivals={p:[] for p in paths};silent=[];refused=[]
with ThreadPoolExecutor(5) as x:
 for o,g in x.map(lambda o:(o,read(o,paths)),[m for m in MACHINES if m!=origin]):
  if g is None:silent.append(o);continue
  for p,z in zip(paths,g):
   if z.get('error')=='refused' and o not in refused:refused.append(o)
   if z.get('base64') is None:continue
   b=base64.b64decode(z['base64'])
   if b!=found[p]:os.makedirs(K+o,exist_ok=True);open(K+o+'/'+sha(p.encode())[:12],'wb').write(b);rivals[p].append((o,sha(b)[:8]))
for p,b in found.items():print('FETCHED',sha(b)[:8],len(b),p[-110:],'| rivals',rivals[p] or 'none')
print('no answer:',silent or 'none','| refused:',refused or 'none')
