"""🕐️ Copies what is new or written again on a silent machine since its last copy, compared by checksum. Reads the worker only, one call at a time, files up to 1 MB. Without --wide: folders with recent unsent work, their parents and new folders below. With --wide: every folder, files written since <since>. Each round has its own folder, so earlier texts stay; texts also go to `unsealed-2026-12-29/texts/<sha256>` and the list `<m>.saved.tsv` is written anew. Obeys only `quiet-g1-<m>`: small copies of unsent work go before `quiet` (main session, 29 December, about 10:56). The candidates also go to `<m>-look.json`; with SEMIO_COPY_LIMIT=<n> more than n of them are only listed. Usage: hour-save.py <m22> <since HH:MM or DD.HH:MM> [--wide] [words that come first]"""
import base64,collections,hashlib,json,os,re,resource,subprocess,sys,time
S=os.path.expanduser('~/.local/share/semio/');U=S+'unsealed-2026-12-29/';R='/Users/ueli/Documents/semio/';H=os.path.dirname(os.path.abspath(__file__));A=[a for a in sys.argv[1:] if a!='--wide'];wide='--wide' in sys.argv;m=A[0];dd,cl=A[1].split('.') if '.' in A[1] else ('29',A[1]);hh,mm=map(int,cl.split(':'));since=time.mktime((2026,12,int(dd),hh,mm,0,0,0,-1))*1000;first=A[2:];K={};SH=collections.defaultdict(set);env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'};t0=time.time()
say=lambda *a:print(time.strftime('%H:%M:%S'),m,*a,flush=True)
import fcntl
LOCK=open(U+f'.{m}.copy-lock','w')
try: fcntl.flock(LOCK,fcntl.LOCK_EX|(0 if wide else fcntl.LOCK_NB))
except OSError: say('a whole look is running, this round is left out');sys.exit(0)
if os.path.exists(U+'g1-'+m+'.edits.json'):
    for p,v in json.load(open(U+'g1-'+m+'.edits.json'))['rows'].items(): K[p]=v['mtimeMs'];SH[p].add(v['sha256'])
for x in(U+m+'.earlier.tsv',U+m+'.saved.tsv'):
    for l in open(x).read().split('\n')[1:] if os.path.exists(x) else ():
        c=l.split('\t')
        if len(c)>5: K[c[0]]=max(K.get(c[0],0),int(c[2]));SH[c[0]].add(c[1])
def turn():
    """Seconds of m18's running turn by the last line of watch-light.py; a silent watch counts as long."""
    f=S+'watch-2026-12-29.log'
    if time.time()-os.path.getmtime(f)>300: return 9999
    with open(f,'rb') as o: o.seek(max(0,os.path.getsize(f)-60000));x=re.findall(r'm18 count .*?turn (\d+)',o.read().decode(errors='replace'))
    return int(x[-1]) if x else 9999
def call(v,q):
    for i in range(8):
        while os.path.exists(S+'hub-slots/quiet-g1-'+m) or m=='m18' and turn()>480: time.sleep(10)
        try:
            t=subprocess.run(['repo','fleet','mesh','call','g1-'+m,v,'--input=-','--json','--language=en'],input=json.dumps(q,ensure_ascii=False).encode(),capture_output=True,timeout=200,env=env,cwd=R).stdout.decode();return json.JSONDecoder().raw_decode(t[t.index('{"'):])[0]['result']['rows']
        except Exception as e: err=type(e).__name__;time.sleep(5)
    say('NO ANSWER to',v,err);sys.exit(3)
skip={".git",".cache","node_modules","target","dist","📤️dist",".venv","__pycache__",".nx","🗑️generated","🗑generated","🤖️generated","🤖generated","⚡️cache",".DS_Store","test-results"};private=re.compile(r'(^|/)(\.env[^/]*|settings\.local\.json|id_(rsa|ed25519)[^/]*|credentials[^/]*|[^/]*\.(pem|key|p12|log))$',re.I)
known={p.rsplit('/',1)[0] for p in K if '/' in p}
if wide: todo=['']
else:
    D=set()
    for p,w in K.items():
        if w>(t0-float(os.environ.get('SEMIO_COPY_DAYS','3'))*86400)*1000:
            d=p.rsplit('/',1)[0] if '/' in p else ''
            for _ in range(3):
                D.add(d)
                if '/' not in d: break
                d=d.rsplit('/',1)[0]
    todo=sorted(D)
asked=set(todo);C={};nf=0;miss=collections.Counter();lastsay=t0
while todo:
    c,todo=todo[:2000 if wide else 1000],todo[2000 if wide else 1000:];got=set()
    for r in call('listing',{'dirs':c}):
        got.add(r['dir'])
        for n,k,z,w in r.get('entries') or []:
            if n in skip or 'cache' in n and '⚡' in n: continue
            p=f"{r['dir']}/{n}" if r['dir'] else n
            if k=='f':
                nf+=1
                if w<=since or private.search(p) or abs(K.get(p,0)-w)<2: continue
                if p not in K:
                    try:
                        s=os.stat(R+p)
                        if s.st_size==z and abs(s.st_mtime*1000-w)<=120000: continue
                    except OSError: pass
                C[p]=(z,w)
            elif k=='d' and p not in asked and (wide or p in known or not os.path.isdir(R+p)): asked.add(p);todo.append(p)
    for q in c:
        if q not in got:
            miss[q]+=1
            if miss[q]<4: todo.append(q)
    if time.time()-lastsay>120: lastsay=time.time();say(len(asked),'folders known,',len(todo),'to go,',nf,'files,',len(C),'to look at')
big=sorted((p for p in C if C[p][0]>1048576),key=lambda p:-C[p][0]);T=sorted((p for p in C if C[p][0]<=1048576),key=lambda p:(not any(q in p.lower() for q in first),-C[p][1]))
json.dump({p:list(C[p]) for p in C},open(U+m+'-look.json','w'),ensure_ascii=False)
if len(C)>int(os.environ.get('SEMIO_COPY_LIMIT','100000')): say('LIST ONLY:',len(C),'files to look at, more than the limit; nothing copied; list in',m+'-look.json;',nf,'files,',len(asked),'folders,',round(time.time()-t0),'s');sys.exit(0)
D=S+f"{m}-unpublished-h{time.strftime('%H%M',time.localtime(t0))}-2026-12-29/";os.makedirs(D+'tree',exist_ok=True);N=collections.Counter();ref=[];again=collections.Counter()
with open(D+'manifest.tsv','w',encoding='utf-8') as M:
    M.write('path\tsha256\tbytes\tmtime_ms\tsha256_live\tclass\tstate\n')
    while T:
        c=[];w=0
        while T and len(c)<200 and (not c or w+C[T[0]][0]<2_950_000): p=T.pop(0);c.append(p);w+=C[p][0]
        got=set()
        for r in call('read',{'paths':c}):
            p=r['path']
            if 'base64' not in r: got.add(p);ref.append((p,str(r.get('error'))[:50]));continue
            b=base64.b64decode(r['base64']);h=hashlib.sha256(b).hexdigest()
            if h!=r['sha256']: continue
            got.add(p);l=R+p;v=hashlib.sha256(open(l,'rb').read()).hexdigest() if os.path.isfile(l) else '-'
            if h==v: N['same as live']+=1;continue
            if h in SH[p]: N['text already copied']+=1;continue
            f=D+'tree/'+p;os.makedirs(os.path.dirname(f),exist_ok=True);open(f+'.part','wb').write(b);os.replace(f+'.part',f)
            if not os.path.exists(U+'texts/'+h): open(U+f'texts/{h}.part{os.getpid()}','wb').write(b);os.replace(U+f'texts/{h}.part{os.getpid()}',U+'texts/'+h)
            M.write('\t'.join((p,h,str(len(b)),str(int(r['mtimeMs'])),v,'only-there' if v=='-' else 'live-other','saved'))+'\n');M.flush();N['COPIED']+=1
        for p in c:
            if p not in got:
                again[p]+=1
                if again[p]<4: T.append(p)
                else: ref.append((p,'never answered'))
say('wide' if wide else 'narrow',len(asked),'folders,',nf,'files;',dict(N),'; refused or gone',len(ref),ref[:3],'; above 1 MB',[(p[-70:],round(C[p][0]/1e6,1)) for p in big[:8]],len(big),'; folders without answer',sum(v>3 for v in miss.values()),';',round(time.time()-t0),'s,',round(resource.getrusage(resource.RUSAGE_SELF).ru_maxrss/2**20),'MB')
print(subprocess.run(['python3','-I',H+'/unsealed-export.py',m],capture_output=True,text=True).stdout.split('\n')[0],flush=True)
print(subprocess.run(['python3','-I',H+'/complete-list.py',m],capture_output=True,text=True).stdout.strip(),flush=True)
open(U+'last-copy.tsv','a').write('\t'.join((m,time.strftime('%Y-%m-%d %H:%M:%S',time.localtime(t0)),'wide' if wide else 'narrow',str(N['COPIED']),str(len(ref)),str(len(big))))+'\n')
json.dump({'big':[(p,*C[p]) for p in big],'refused':ref},open(D+'not-copied.json','w'),ensure_ascii=False)
