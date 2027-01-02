"""🔁️ Rings when an older text comes back over one that landed from the hub, and ends after that round so that its starter hears it; start it again with a later time. Older means: the sent text stood in this file's history before the landing, or that Mac held it unsent before the landing (own-texts-record). Ordinary new work over a landed text is not told. Lays the landed text again by itself, held, as joined-again-sent-over-<time>, if nothing of the sender's is lost by that: the text stood in the history, or the stage that landed had read it (readAndJoined). Otherwise it only rings. Never touches live. Usage, from the checkout root: python3 -I landed-and-sent-over.py <hours to run> <since, as YYYY-MM-DDTHH:MM> [--ring-only] [--once]"""
import glob,hashlib,json,os,subprocess,sys,tempfile,time
D=os.path.dirname(os.path.abspath(__file__));W='/Users/Shared/semio-store/v1/';end=time.time()+3600*float(sys.argv[1]);since=time.mktime(time.strptime(sys.argv[2],'%Y-%m-%dT%H:%M'));A={};H={};told=set()
blob=lambda s:(glob.glob(W+'blobs/'+s[:2]+'/'+s+'*') or [None])[0]
def lines(f):return open(f,encoding='utf8',errors='replace').read().split('\n') if f and os.path.isfile(f) and os.path.getsize(f)<2<<20 else None
def held_before(mac,sha,t):
    f=os.path.expanduser(f'~/.local/share/semio/own-texts-record/{mac}.tsv')
    for c in (l.split('\t') for l in open(f,encoding='utf8',errors='replace')) if os.path.isfile(f) else ():
        if len(c)>2 and c[1]==sha:
            try:return time.mktime(time.strptime(c[2],'%d.%m.%Y %H:%M:%S'))<t
            except ValueError:return True
    return False
def read_by_landing(path,landed,sha):
    for f in glob.glob(os.path.expanduser('~/.local/share/semio/*-stage/stage.json')):
        o=os.path.dirname(f)+'/tree/'+path
        if not os.path.isfile(o) or hashlib.sha256(open(o,'rb').read()).hexdigest()!=landed:continue
        try:T=(json.load(open(f,encoding='utf8')).get('readAndJoined') or {}).get('texts',[])
        except (ValueError,AttributeError):continue
        if any(x.get('path')==path and len(x.get('sha256',''))>=12 and sha.startswith(x['sha256'][:12]) for x in T):return os.path.basename(os.path.dirname(f))
def lay(path,sha,t):
    n='joined-again-sent-over-'+time.strftime('%H%M%S',time.localtime(t))
    with tempfile.NamedTemporaryFile('w',suffix='.json',encoding='utf8') as j:
        json.dump({path:blob(sha)},j,ensure_ascii=False);j.flush();r=subprocess.run(['python3','-I',D+'/lay-set.py',n,'A landed text that a Mac sent its older one over',j.name],capture_output=True,text=True)
    return n+'-stage' if r.returncode==0 else 'NOT LAID: '+(r.stderr or r.stdout).strip()[-160:]
while time.time()<end:
    for f in glob.glob(W+'origins/*/segments/*.jsonl'):
        n=os.path.getsize(f);a=A.get(f,0)
        if n<=a:continue
        with open(f,'rb') as h:h.seek(a);d=h.read()
        k=d.rfind(b'\n')+1;A[f]=a+k;m=f.split('/')[-3]
        for l in d[:k].split(b'\n'):
            try:r=json.loads(l);t=int(r['hlc'].split('-')[0])/1000
            except (ValueError,KeyError):continue
            if '🎫️tickets' not in r['path'] and '🚧️blockers' not in r['path']:H.setdefault(r['path'],[]).append((t,m,r.get('sha256') or ''))
    rung=False
    for p,h in H.items():
        h.sort()
        for i,((u,a,s),(t,m,n)) in enumerate(zip(h,h[1:])):
            if t<since or a!='g1-server' or m=='g1-server' or not s or not n or s==n or (p,n) in told or not os.path.isfile(p):continue
            told.add((p,n));old=lines(blob(s))
            if old is None:continue
            live=set(lines(p) or []);gone=[x.strip() for x in old if x.strip() and x not in live]
            if not gone:continue
            early=any(x[2]==n for x in h[:i])
            if not early and not held_before(m,n,u):continue
            why='it stood there before the landing' if early else read_by_landing(p,s,n);last=h[-1][2]==n
            print(time.strftime('%H:%M:%S',time.localtime(t)),m,'sent',n[:12],'over the landed',s[:12],p,'| lines gone',len(gone),'|',' / '.join(x[:90] for x in gone[:2]),'\n   ',(f'nothing of the sender is lost ({why}): '+('would be laid again' if '--ring-only' in sys.argv else lay(p,s,t))) if why and last else 'TO READ: '+('a later text stands there already' if why else 'the sent text may hold something of its own'),flush=True);rung=True
    if rung or '--once' in sys.argv:break
    time.sleep(45)
