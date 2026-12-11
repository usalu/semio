import sys,os,re,hashlib,importlib.util,collections
apply='--apply' in sys.argv
sys.argv=['x','none']
d=os.path.dirname(os.path.abspath(__file__))
s=importlib.util.spec_from_file_location('s',d+'/stale-revert-sentinel.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
m.db.execute('pragma busy_timeout=120000')
S='/private/tmp/claude-501/s/608184944292/scratchpad/stale-sentinel/'
rx=re.compile(r'''(?:from\s*|import\s*\(\s*|import\s+|require\(\s*)["'](\.{1,2}/[^"']+)["']''')
miss=collections.defaultdict(set)
for l in open(S+'importers.txt').read().splitlines():
    f=os.path.normpath(m.R+l)
    try:t=open(f,encoding='utf-8',errors='replace').read()
    except Exception:continue
    for spec in rx.findall(t):
        tp=os.path.normpath(os.path.join(os.path.dirname(f),spec))
        if not os.path.exists(tp):miss[tp].add(l)
print('missing targets',len(miss))
res=collections.Counter();out=[]
for tp,imp in sorted(miss.items()):
    p=os.path.relpath(tp,m.R)
    if p.startswith('.git/') or '/.cache/' in p:continue
    r=m.db.execute('select hlc,org,op,sha from ev where path=? order by ms desc,seq desc limit 1',(p,)).fetchone()
    if not r:res['no-journal']+=1;continue
    if r[2]!='put':res['newest-op-'+str(r[2])]+=1;continue
    if r[1]=='g1-m03':res['own-put-then-missing']+=1;continue
    try:dd=open(m.V+'blobs/'+r[3][:2]+'/'+r[3],'rb').read()
    except Exception:res['blob-missing']+=1;continue
    if hashlib.sha256(dd).hexdigest()!=r[3]:res['blob-corrupt']+=1;continue
    if apply and not m.report_only(p):
        os.makedirs(os.path.dirname(tp),exist_ok=True);t=tp+'.restore-tmp';open(t,'wb').write(dd);os.replace(t,tp)
        with open(m.LOG,'a') as f:f.write('| dangling | `%s` | missing-file, imported by %s | - | - | %s | %s | %s |\n'%(p,sorted(imp)[0][2:],r[3][:12],r[1],m.fmt(int(r[0].split('-')[0]))))
    res['restored' if apply else 'would-restore']+=1;out.append((p,r[1],sorted(imp)[0][-60:]))
print(dict(res))
for o in out:print(*o)
