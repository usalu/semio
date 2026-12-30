"""⏳️ How long edits of a machine took from being written to being in its journal: its puts of the last days (or since <hours> ago), against size and time of writing of the same file on its disk now. Only files whose last put is this machine's and whose size still fits count. Reads journal, blobs' sizes in the events, and one kind of mesh call (listing). Usage: send-delay.py <m10> [hours]"""
import collections,glob,json,os,subprocess,sys,time
m=sys.argv[1];h=float(sys.argv[2]) if len(sys.argv)>2 else 48;t0=time.time();S=(t0-h*3600)*1000;L={}
for g in glob.glob('/Users/Shared/semio-store/v1/origins/g1-'+m+'/segments/*.jsonl'):
    if '/._' in g or os.path.getmtime(g)*1000<S: continue
    for l in open(g,errors='replace'):
        try:r=json.loads(l)
        except ValueError: continue
        if int(r['hlc'][:13])>=S: L[r['path']]=(int(r['hlc'][:13]),r['operation'],r.get('bytes'))
P={p:v for p,v in L.items() if v[1]=='put'};D=sorted({p.rsplit('/',1)[0] if '/' in p else '' for p in P});F={};env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'}
for i in range(0,len(D),1000):
    t=subprocess.run(['repo','fleet','mesh','call','g1-'+m,'listing','--input=-','--json','--language=en'],input=json.dumps({'dirs':D[i:i+1000]},ensure_ascii=False).encode(),capture_output=True,timeout=150,env=env,cwd='/Users/ueli/Documents/semio').stdout.decode()
    for x in json.JSONDecoder().raw_decode(t[t.index('{"'):])[0]['result']['rows']:
        for n,k,z,w in x.get('entries') or []:
            if k=='f': F[(x['dir']+'/' if x['dir'] else '')+n]=(z,w)
d=[];later=[];c=collections.Counter()
for p,(q,_,b) in P.items():
    if p not in F: c['gone']+=1;continue
    z,w=F[p]
    if w>q+1500: c['written after the put']+=1;later.append((w,q,p,z,b));continue
    if z!=b: c['other size, older date']+=1;continue
    d.append(((q-w)/1000,q,p))
d.sort();n=len(d);f=lambda t:time.strftime('%d. %H:%M:%S',time.localtime(t/1000));q=lambda x:round(d[min(n-1,int(n*x))][0],1) if n else None
print(m,len(L),'paths in',h,'h; measured',n,'| seconds: half',q(.5),'| 75 %',q(.75),'| 90 %',q(.9),'| 95 %',q(.95),'| most',q(1),'| over 60 s',sum(x[0]>60 for x in d),'| over 10 min',sum(x[0]>600 for x in d),dict(c))
for x in d[-6:][::-1]: print('   ',round(x[0]/60,1),'min, sent',f(x[1]),x[2][-100:])
for w,q_,p,z,b in sorted(later,reverse=True)[:8]: print('    after its put:',f(w),'put',f(q_),'size',z,b,p[-95:])
json.dump({'later':later,'slow':d[-60:]},open(os.path.expanduser(f'~/.local/share/semio/{m}-send-delay.json'),'w'),ensure_ascii=False)
