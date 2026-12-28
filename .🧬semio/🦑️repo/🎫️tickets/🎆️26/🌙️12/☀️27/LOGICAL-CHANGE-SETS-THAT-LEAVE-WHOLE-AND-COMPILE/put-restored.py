#!/usr/bin/env python3
"""🚪️ Puts a restored stage live under the standing yes of 27 December 2026 (new files only, no rival, sender's bytes, check clean): `put-restored.py <stage> <origin> <why it blocks> [--put]`; without `--put` it only tests the conditions."""
import base64,hashlib,json,os,re,subprocess,sys,time
from concurrent.futures import ThreadPoolExecutor
__import__('os').environ['SEMIO_REPO_SELF_REINSTALL']='off'
a=[x for x in sys.argv[1:] if x!='--put'];stage,origin,why=a;R='/Users/ueli/Documents/semio/';H=os.path.expanduser('~/.local/share/semio/');S=H+stage+'/tree/'
if time.strftime('%Y-%m-%d')!='2026-12-27':sys.exit('the standing yes was for 27 December only')
P=list(json.load(open(H+stage+'/stage.json'))['bases']);sha=lambda b:hashlib.sha256(b).hexdigest();mine={p:open(S+p,'rb').read() for p in P}
disk={os.path.relpath(os.path.join(d,f),S) for d,_,fs in os.walk(S) for f in fs}
if disk!=set(P):sys.exit('stage.json and tree differ')
bad=[p for p in P if re.search(r'(^|/)(AGENTS|CLAUDE)\.md$|✋️holds|(^|/)\.git(/|$)|🔄️native/|\.(dylib|so|dll|node|wasm|exe)$',p) or '..' in p.split('/') or len(R+p)>255]
if bad:sys.exit('excluded path: '+bad[0])
there=[p for p in P if os.path.lexists(R+p)]
if there:sys.exit('already on live: '+there[0])
want=set(P)
for o in os.listdir('/Users/Shared/semio-store/v1/origins'):
 d=f'/Users/Shared/semio-store/v1/origins/{o}/segments/'
 for f in sorted(os.listdir(d)) if os.path.isdir(d) else []:
  for l in open(d+f,errors='replace'):
   if '"delete"' not in l:continue
   try:e=json.loads(l)
   except ValueError:continue
   if e.get('operation')=='delete' and e.get('path') in want:sys.exit(f"DELETED before by {o}: {e['path']}: not a gap, ask why the importer is back")
past=subprocess.run(['git','--no-optional-locks','-c','core.quotepath=false','log','--format=','--diff-filter=D','--name-only','--no-renames','HEAD','--']+[':(literal)'+p for p in P],stdout=subprocess.PIPE,cwd=R,timeout=90)
if past.returncode or past.stdout.strip():sys.exit('git: deleted before or not readable: '+past.stdout.decode().strip()[:200])
def guard(paths,known=set()):
 new=[p for p in paths if p not in known and not os.path.exists('/Users/ueli/Documents/semio/'+p)]
 if new:
  r=subprocess.run(['python3','-I','/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/deleted-before.py',*new],stdout=subprocess.PIPE)
  if r.returncode:sys.exit(print('STOP, deleted before or history not readable:\n'+r.stdout.decode()) or 6)
  known.update(new)
guard([os.path.relpath(os.path.join(d,f),S) for d,_,F in os.walk(S) for f in F])
def bare(p,b):
 t=b.decode('utf8','replace')
 if p.endswith(('.ts','.tsx','.mjs')):t=re.sub(r'^\s*/\*[\s\S]*?\*/|^\s*//.*$','',t,flags=re.M)
 return re.sub(r'\s+',' ',t).strip()
def read(o):
 for _ in(1,2):
  try:return o,json.loads(subprocess.run(['repo','fleet','mesh','call',o,'read','--input='+json.dumps({"paths":P},ensure_ascii=False),'--json'],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,cwd=R,env={**os.environ,'SEMIO_LANGUAGE':'en'},timeout=50).stdout)['result']['rows']
  except Exception:pass
 return o,None
notes=[]
with ThreadPoolExecutor(6) as x:
 for o,rows in x.map(read,['g1-m%02d'%i for i in(1,2,3,5,6,7,8,10,11,12,14,15,16,17,18,20,21,22)]):
  if rows is None:
   if o==origin:sys.exit('the sender does not answer')
   notes.append(o+' no answer');continue
  for p,z in zip(P,rows):
   if z.get('base64') is None:
    if o==origin:sys.exit('the sender no longer has '+p)
    if z.get('error') not in(None,'missing'):notes.append(o+' '+str(z.get('error')))
    continue
   b=base64.b64decode(z['base64'])
   if b==mine[p]:continue
   if o==origin:sys.exit('the sender changed '+p)
   if bare(p,b)!=bare(p,mine[p]):sys.exit(f'RIVAL on {o}: {p}')
   k=H+'restore-reads/'+time.strftime('%Y-%m-%d')+'/'+o+'/';os.makedirs(k,exist_ok=True);open(k+sha(p.encode())[:12],'wb').write(b);notes.append(f'{o} same code, other comments: tell its author')
check=subprocess.run([os.path.expanduser('~/.bun/bin/bun'),R+'🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group/🧰️tool-check/📜️script.ts','--root',R[:-1],'--language=en','--from',H+stage,'--live'],stdout=subprocess.PIPE,cwd=R,timeout=110)
print(check.stdout.decode().strip().split('\n')[-1],'|',', '.join(sorted(set(notes))) or 'all machines compared')
if check.returncode:sys.exit('the tool check does not pass')
if any('📺️renderer' in p for p in P):
 import glob as g
 r=subprocess.run([g.glob(os.path.expanduser('~/Library/Caches/semio/runtimes/bun/*/bun'))[0],R+'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/ui-bundle-check.ts',H+stage],stdout=subprocess.PIPE,cwd=R,timeout=60).stdout.decode();print(r.strip()[:500])
 if 'FAILS' in r:sys.exit('the renderer still does not bundle with it; nothing put')
if '--put' not in sys.argv:sys.exit(print('all conditions hold; nothing put') or 0)
for p in P:
 os.makedirs(os.path.dirname(R+p),exist_ok=True)
 with open(R+p,'xb') as f:f.write(mine[p])
 with open(H+'m10-restored-live.tsv','a',encoding='utf8') as f:f.write('\t'.join([p,sha(mine[p]),time.strftime('%H:%M:%S'),origin,'change-sets, standing yes',why])+'\n')
 print('PUT',sha(mine[p])[:8],p)
