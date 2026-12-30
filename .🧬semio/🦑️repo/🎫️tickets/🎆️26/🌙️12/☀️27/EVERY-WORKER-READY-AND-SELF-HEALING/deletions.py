"""🗑️ What a machine has deleted in the folders its packages touch, and live still has: compares live's entries of these folders and of the two levels above with the machine's own listing. A file counts only when it is older than <since> on live's side (first journal entry, or the last commit before that time) so that what others made lately and has not arrived there is not taken for a deletion. Writes `deletes.json` into each `<m>-bring-*-stage` (path, live's digest, whole folder gone or single file) and changes nothing else. Usage: deletions.py <m08> <since DD HH:MM> [stage name part]"""
import collections,glob,hashlib,json,os,re,subprocess,sys,time
L=os.path.expanduser('~/.local/share/semio/');R='/Users/ueli/Documents/semio/';m=sys.argv[1];x=time.localtime();hh,mm=map(int,sys.argv[3].split(':'));since=time.mktime((2026,12,int(sys.argv[2]),hh,mm,0,0,0,-1))*1000;part=sys.argv[4] if len(sys.argv)>4 else '';env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'};genv={**env,'GIT_CONFIG_COUNT':'1','GIT_CONFIG_KEY_0':'core.fsmonitor','GIT_CONFIG_VALUE_0':'false','GIT_OPTIONAL_LOCKS':'0'}
skip=re.compile(r'(^|/)(🗑️?generated|🤖️?generated|node_modules|target|dist|📤️dist|__pycache__|\.cache|\.venv|\.DS_Store|test-results|[^/]*⚡[^/]*cache)(/|$)|(^|/)\._');stages=[d for d in sorted(glob.glob(L+m+'-bring-*'+part+'*-stage')) if os.path.isfile(d+'/stage.json')];S={};D=set()
for d in stages:
    b=json.load(open(d+'/stage.json'))['bases'];S[d]=b
    for p in b:
        q=p.split('/')[:-1]
        for k in range(3):
            if len(q)-k>=3: D.add('/'.join(q[:len(q)-k]))
D=sorted(d for d in D if os.path.isdir(R+d) and not skip.search(d));H={};i=0;bad=0
while i<len(D):
    c=D[i:i+800]
    while os.path.exists(L+'hub-slots/quiet-g1-'+m): time.sleep(10)
    try:
        t=subprocess.run(['repo','fleet','mesh','call','g1-'+m,'listing','--input=-','--json','--language=en'],input=json.dumps({'dirs':c},ensure_ascii=False).encode(),capture_output=True,timeout=150,env=env,cwd=R).stdout.decode();r=json.JSONDecoder().raw_decode(t[t.index('{"'):])[0]['result']
    except Exception:
        bad+=1;time.sleep(5)
        if bad>6: sys.exit(m+': no answer')
        continue
    for w in r['rows']: H[w['dir']]={e[0] for e in w.get('entries') or []} if 'error' not in w else None if w['error']=='missing' else 0
    rest=r.get('rest') or [];D[i:i+800]=[y for y in c if y not in rest];i+=len(c)-len(rest);D+=[y for y in rest if y not in D[i:]]
COMMIT=subprocess.run(['git','rev-list','-1',f'--before={int(since/1000)}','HEAD'],capture_output=True,cwd=R,env=genv).stdout.decode().strip()
C={}
for d in D:
    h=H.get(d,0)
    if h==0: continue
    for n in os.listdir(R+d):
        p=d+'/'+n
        if skip.search(p) or h is not None and n in h: continue
        if os.path.isdir(R+p):
            for a,ds,fs in os.walk(R+p):
                ds[:]=[y for y in ds if not skip.search(a[len(R):]+'/'+y)]
                for f in fs:
                    if not skip.search(a[len(R):]+'/'+f): C[a[len(R):]+'/'+f]='folder'
        elif os.path.isfile(R+p): C.setdefault(p,'file')
first={}
if C:
    for g in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
        if '/._' in g: continue
        for l in open(g,errors='replace'):
            a=l.find('"path":"');p=l[a+8:l.find('"',a+8)]
            if p in C:
                t=int(re.search(r'"hlc":"(\d{13})',l)[1])
                if t<first.get(p,9e15): first[p]=t
    old=set(subprocess.run(['git','-c','core.quotepath=off','ls-tree','-r','--name-only',COMMIT],capture_output=True,cwd=R,env=genv).stdout.decode().split('\n'))&set(C)
G=[p for p in C if p in old or first.get(p,9e15)<since];late=len(C)-len(G);print(time.strftime('%T'),m,len(D),'folders; live has and the machine has not',len(C),'; too young to judge',late,'; deleted there',len(G))
for d in stages:
    F={'/'.join(p.split('/')[:-1-k]) for p in S[d] for k in range(3) if len(p.split('/'))-1-k>=3};E=[{'path':p,'live':hashlib.sha256(open(R+p,'rb').read()).hexdigest(),'how':C[p]} for p in sorted(G) if p not in S[d] and any(p.startswith(f+'/') for f in F)]
    json.dump(E,open(d+'/deletes.json','w'),ensure_ascii=False,indent=0);E and print('  ',os.path.basename(d)[:-6],len(E),collections.Counter(e['how'] for e in E).most_common(),[e['path'][-90:] for e in E[:2]])
