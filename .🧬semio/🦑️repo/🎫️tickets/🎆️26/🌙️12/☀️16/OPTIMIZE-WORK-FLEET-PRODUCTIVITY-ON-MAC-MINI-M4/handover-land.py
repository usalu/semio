"""🛬️ Phase 2 lander (write-only; handover-plan.py is the read-only plan; any argument containing "dry" is refused with exit 64): closes the landable files of one worker over their imports (new modules and superset exporters come from the worker; importers whose imports stay open are held), then writes them 5 per batch, 15 s apart, verifying the target sha right before each write."""
import json,os,sys,time,hashlib,subprocess,stat
if any('dry' in a.lower() for a in sys.argv[1:]):print('refused: handover-land.py only writes; handover-plan.py is the read-only plan');sys.exit(64)
O=sys.argv[1];ROOT='/Users/ueli/Documents/semio/'
S='/private/tmp/claude-501/s/987926394926/scratchpad/sf/'
H=os.path.dirname(os.path.abspath(__file__))+'/'
LOG=H+'handover-landed.json'
log=json.load(open(LOG)) if os.path.exists(LOG) else {'landed':[],'skipped':[]}
def sha(p):
    try:return hashlib.sha256(open(p,'rb').read()).hexdigest()
    except FileNotFoundError:return None
plan=json.load(open(S+'plan.json'))
only=sys.argv[2:] 
rows=[x for x in plan if x['origin']==O and x['verdict']=='landable' and (not only or any(k in x['path'] for k in only))]
HOLD=[('/tree/🧰️framework','source mirror inside a ticket folder (rule: no source copies in tickets; discovery risk)'),('/new/🧰️framework','source mirror inside a ticket folder'),('/base/🧰️framework','source mirror inside a ticket folder'),('🔺️output/🦀️.rs','held: crate not in any layout target and no before/after compile possible'),('🧊️gltf/📜️formats/','held: gltf workspace Cargo.lock is already out of date, no before/after test possible')]
keep=[]
for x in rows:
    h=[w for k,w in HOLD if k in x['path']]
    if x['path'].endswith(('.rs','Cargo.toml','Cargo.lock')):h=h or ['no Rust or Cargo files (RUSTRULE: every Rust change rebuilds all workers)']
    if (h or len(x['path'])>256) and not any(k['path']==x['path'] and k['origin']==O for k in log['skipped']):log['skipped'].append({'origin':O,'path':x['path'],'reason':h[0] if h else 'path longer than 256 characters'})
    if not(h or len(x['path'])>256):keep.append(x)
rows=keep
sys.path.insert(0,'/private/tmp/claude-501/s/987926394926/scratchpad/next-install');import import_gate,base64
def fetch(path):
    r=subprocess.run(['/private/tmp/claude-501/s/987926394926/scratchpad/mc.sh',O,'read',json.dumps({'paths':[path]},ensure_ascii=False)],capture_output=True,text=True,env={**os.environ,'CAP':'90000000'})
    row=json.loads(r.stdout)['answer']['result']['rows'][0]
    if not row.get('base64'):return None
    b=base64.b64decode(row['base64']);assert hashlib.sha256(b).hexdigest()==row['sha256'];return b
overlay={x['path']:open(x['loc'],'rb').read() for x in rows}
added,left=import_gate.close_over(ROOT,overlay,fetch)
os.makedirs(os.path.expanduser('~/.local/share/semio/handover-closure/')+O,exist_ok=True)
for a in added:
    f=os.path.expanduser('~/.local/share/semio/handover-closure/')+O+'/'+hashlib.sha256(overlay[a]).hexdigest();open(f,'wb').write(overlay[a])
    rows.append({'origin':O,'path':a,'verdict':'landable','loc':f,'sha':hashlib.sha256(overlay[a]).hexdigest(),'live':sha(ROOT+a)});print(O,'closure adds',a)
held={i for i,_,_ in left}
for i,t,n in left:log['skipped'].append({'origin':O,'path':i,'reason':'held: import '+(n or 'module')+' from '+t+' would not resolve after the landing'})
rows=[x for x in rows if x['path'] not in held]
def rank(x):
    p=x['path']
    if p.endswith('.json') or '🧬️schema' in p:return 0
    if p.endswith(('.md',)):return 3
    if '🧪️tests' in p or '.test.' in p:return 2
    return 1
rows.sort(key=lambda x:(rank(x),x['path']))
n=0
for x in rows:
    p=ROOT+x['path'];data=open(x['loc'],'rb').read()
    if hashlib.sha256(data).hexdigest()!=x['sha']:log['skipped'].append({'origin':O,'path':x['path'],'reason':'saved copy sha mismatch'});continue
    cur=sha(p)
    if cur!=x['live']:log['skipped'].append({'origin':O,'path':x['path'],'reason':'target sha changed since plan','assumed':x['live'],'now':cur});continue
    os.makedirs(os.path.dirname(p),exist_ok=True)
    mode=os.stat(p).st_mode if cur else (os.stat(x['loc']).st_mode&0o777)
    if cur is None and x['path'].endswith(('.sh','.py','.cjs','.mjs')) and os.stat(x['loc']).st_mode&0o111:mode=os.stat(x['loc']).st_mode&0o777
    if cur is None and not mode&0o200:mode|=0o600
    tmp=p+'.ho-tmp';open(tmp,'wb').write(data);os.chmod(tmp,stat.S_IMODE(mode) or 0o644);os.replace(tmp,p)
    log['landed'].append({'origin':O,'path':x['path'],'shaBefore':cur,'shaLanded':hashlib.sha256(data).hexdigest(),'shaWorker':x['sha'],'time':time.strftime('%Y-%m-%d %H:%M:%S'),'saved':x['loc']})
    n+=1
    if n%5==0:json.dump(log,open(LOG,'w'),ensure_ascii=False,indent=1);time.sleep(16)
json.dump(log,open(LOG,'w'),ensure_ascii=False,indent=1)
print(O,'landed',sum(1 for l in log['landed'] if l['origin']==O),'skipped',[s for s in log['skipped'] if s['origin']==O])
