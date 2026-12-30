"""🔦️ Files on a machine that sends, whose text neither live nor any journal has: looks into the folders of its puts of the last <hours>, their parents and new folders below, at everything written in that time. Copies such texts to the hub (up to 1 MB) and names them with their time. Texts written in the last 3 minutes are listed apart, they may be on their way. Reads the machine only. Usage: unsent-now.py <m10> [hours]"""
import base64,glob,hashlib,json,os,subprocess,sys,time
deep='--deep' in sys.argv;only=[]
if deep: sys.argv.remove('--deep')
m=sys.argv[1];h=float(sys.argv[2]) if len(sys.argv)>2 else 48;t0=time.time();S=(t0-h*3600)*1000;R='/Users/ueli/Documents/semio/';H=os.path.expanduser('~/.local/share/semio/');env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'};D=set();f=lambda t:time.strftime('%d. %H:%M:%S',time.localtime(t/1000))
def ev(o,fn):
    for g in glob.glob('/Users/Shared/semio-store/v1/origins/'+o+'/segments/*.jsonl'):
        if '/._' in g or os.path.getmtime(g)*1000<S: continue
        for l in open(g,errors='replace'):
            try:r=json.loads(l)
            except ValueError: continue
            fn(r)
def dirs(r):
    d=r['path'].rsplit('/',1)[0] if '/' in r['path'] else ''
    if int(r['hlc'][:13])>=S:
        for _ in range(3):
            D.add(d)
            if '/' not in d: break
            d=d.rsplit('/',1)[0]
ev('g1-'+m,dirs)
def call(v,q):
    t=subprocess.run(['repo','fleet','mesh','call','g1-'+m,v,'--input=-','--json','--language=en'],input=json.dumps(q,ensure_ascii=False).encode(),capture_output=True,timeout=150,env=env,cwd=R).stdout.decode();return json.JSONDecoder().raw_decode(t[t.index('{"'):])[0]['result']['rows']
skip={".git",".cache","node_modules","target","dist","📤️dist",".venv","__pycache__",".nx","🗑️generated","🗑generated","🤖️generated","🤖generated",".DS_Store","test-results"};C={};todo=sorted(D);asked=set(todo);nf=0
print(time.strftime('%H:%M:%S'),len(todo),'folders to list',flush=True)
while todo:
    c,todo=todo[:1000],todo[1000:]
    for r in call('listing',{'dirs':c}):
        for n,k,z,w in r.get('entries') or []:
            if n in skip or 'cache' in n and '⚡' in n: continue
            p=f"{r['dir']}/{n}" if r['dir'] else n
            if k=='f':
                nf+=1
                if w>=S and not n.startswith('.env') and not n.endswith(('.log','.pem','.key')):
                    try:s=os.stat(R+p);same=s.st_size==z and abs(s.st_mtime*1000-w)<120000
                    except OSError: same=False
                    if not same: C[p]=(z,w)
            elif k=='d' and p not in asked and not os.path.isdir(R+p):
                asked.add(p);only.append(p)
                if deep: todo.append(p)
print(time.strftime('%H:%M:%S'),nf,'files listed,',len(C),'to read; folders live does not have (not entered without --deep):',len(only),only[:6],flush=True)
big=[p for p in C if C[p][0]>1048576];T=[p for p in C if C[p][0]<=1048576];X={};q=list(T);t=0
while q and t<400:
    t+=1;c=[];w=0
    while q and len(c)<200 and (not c or w+C[q[0]][0]<2_900_000): p=q.pop(0);c.append(p);w+=C[p][0]
    for r in call('read',{'paths':c}):
        if 'base64' in r: b=base64.b64decode(r['base64']);X[r['path']]=(hashlib.sha256(b).hexdigest(),b,r['mtimeMs'])
        elif 'error' in r: X[r['path']]=None
    q+=[p for p in c if p not in X]
O={}
for p,x in X.items():
    if x:
        l=R+p;v=hashlib.sha256(open(l,'rb').read()).hexdigest() if os.path.isfile(l) else '-'
        if v!=x[0]: O[p]=(x[0],x[1],x[2],v)
J={p:[] for p in O}
for o in os.listdir('/Users/Shared/semio-store/v1/origins'): ev(o,lambda r:J[r['path']].append((r['hlc'],r.get('sha256'),r['operation'])) if r.get('path') in J else None)
new=[(w,p,v,'last in journal '+(f(int(max(J[p])[0][:13]))+' '+max(J[p])[0].split('-',2)[2]+' '+max(J[p])[2] if J[p] else 'none in this time')) for p,(s,b,w,v) in O.items() if not any(e[1]==s for e in J[p])]
oldn=[(w,p,s,v) for p,(s,b,w,v) in O.items() if any(e[1]==s for e in J[p])];old=len(O)-len(new);fresh=[x for x in new if x[0]>(time.time()-180)*1000];U=[x for x in new if x not in fresh]
Z=H+f"{m}-unpublished-now{time.strftime('%H%M')}-2026-12-29/";os.makedirs(Z+'tree',exist_ok=True)
with open(Z+'manifest.tsv','w') as M:
    M.write('path\tsha256\tbytes\tmtime_ms\tsha256_live\tclass\tstate\n')
    for w,p,v,_ in new:
        b=O[p][1];os.makedirs(os.path.dirname(Z+'tree/'+p),exist_ok=True);open(Z+'tree/'+p,'wb').write(b);M.write('\t'.join((p,O[p][0],str(len(b)),str(int(w)),v,'only-there' if v=='-' else 'live-other','saved'))+'\n')
print(time.strftime('%H:%M:%S'),m,len(asked),'folders,',nf,'files,',len(C),'compared; NOWHERE ELSE',len(U),'; written in the last 3 min',len(fresh),'; an older text the journal knows',old,'; above 1 MB',len(big),'; refused',sum(x is None for x in X.values()),';',round(time.time()-t0),'s')
for w,p,v,j in sorted(U)[-40:]: print('  ',f(w),'live '+('has none' if v=='-' else 'other'),'|',j,'|',p[-120:])
for p in big[:5]: print('   >1MB',f(C[p][1]),p[-100:])
for w,p,s,v in sorted(oldn)[-25:]: print('   older text kept:',f(w),s[:8],'live',v[:8],'| last in journal',f(int(max(J[p])[0][:13])),max(J[p])[0].split('-',2)[2],(max(J[p])[1] or 'delete')[:8],'|',p[-110:])
