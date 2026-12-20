"""🛬️ Phase 2 lander: writes the landable files of one worker, 5 per batch, 15 s apart, verifying the target sha right before each write."""
import json,os,sys,time,hashlib,subprocess,stat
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
