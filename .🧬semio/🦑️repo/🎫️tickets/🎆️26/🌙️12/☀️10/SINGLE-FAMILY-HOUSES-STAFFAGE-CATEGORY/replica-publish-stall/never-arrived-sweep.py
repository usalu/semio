#!/usr/bin/env python3
"""🕳️ Restore never-arrived authored puts: newest put within the window, no delete, no local file. See stale-revert-sentinel.py for the shared rules."""
import sys,os,glob,time,hashlib,subprocess,importlib.util,collections
apply='--apply' in sys.argv
hours=next((float(a[8:]) for a in sys.argv if a.startswith('--hours=')),6.0)
sys.argv=['x','none']
d=os.path.dirname(os.path.abspath(__file__))
s=importlib.util.spec_from_file_location('s',d+'/stale-revert-sentinel.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
m.db.execute('pragma busy_timeout=300000')
m.index()
now=time.time()*1000
held=set(m.held_paths())
last={}
for ms,org,op,p,h in m.db.execute('select ms,org,op,path,sha from ev where ms>? order by ms,seq',(now-hours*3600000,)):last[p]=(ms,org,op,h)
c=collections.Counter()
def imported(p):
    n=os.path.basename(os.path.dirname(p))
    try:r=subprocess.run(['grep','-rlF','--include=*.ts','--include=*.mjs','--include=*.js','--include=*.rs',n,m.R+'🧰️framework',m.R+'🎓️teaching'],capture_output=True,timeout=120)
    except subprocess.TimeoutExpired:return False
    return bool(r.stdout.strip())
for p,(ms,org,op,h) in sorted(last.items()):
    if op!='put':c['newest-not-put']+=1;continue
    if p.startswith('.git/') or '/.git/' in p or p.endswith('.restore-tmp') or '/.cache/' in p or '/🗑️generated/' in p:c['skip-path']+=1;continue
    f=m.R+p
    if os.path.lexists(f):continue
    c['candidate']+=1
    if ms>now-120000:c['too-recent']+=1;continue
    if org in m.FOUR or org=='g1-m03':c['stale-or-own-origin']+=1;continue
    if p in held:c['held']+=1;continue
    if m.report_only(p):c['staffage']+=1;print(p,'report-only-staffage',org,m.fmt(ms),h[:8]);continue
    if m.bad_target(ms):c['bad-window']+=1;continue
    if m.db.execute("select 1 from ev where path=? and op!='put' limit 1",(p,)).fetchone():c['has-delete']+=1;continue
    b=glob.glob(m.V+'blobs/'+h[:2]+'/'+h)
    if not b:c['no-blob']+=1;continue
    data=open(b[0],'rb').read()
    if hashlib.sha256(data).hexdigest()!=h:c['blob-mismatch']+=1;continue
    dr=os.path.dirname(f)
    if not os.path.isdir(dr) and not imported(p):c['no-parent-no-importer']+=1;continue
    if not apply:c['would-restore']+=1;print(p,'would-restore',org,m.fmt(ms),h[:8]);continue
    os.makedirs(dr,exist_ok=True)
    if os.path.lexists(f):continue
    t=f+'.restore-tmp';open(t,'wb').write(data);os.replace(t,f)
    open(m.LOG,'a').write('| gap-never-arrived | `%s` | absent; newest put %s %s, no delete | - | - | %s | %s | %s | |\n'%(p,org,m.fmt(ms),h[:8],org,m.fmt(ms)))
    c['restored']+=1;print(p,'restored',org,m.fmt(ms),h[:8])
print('never-arrived:',' '.join('%s=%d'%kv for kv in sorted(c.items())) or 'nothing')
