"""🚑️ Copies named files of a worker to the hub without any comparison first, in several calls at once: norm and bim first, tickets last. Reads the worker only; checks every text by its checksum. Usage: fast-save.py <m08> <folder> <calls at once> <listing>…  (files a manifest beside a listing already names are left out)"""
import base64,glob,hashlib,json,os,subprocess,sys,threading,time
S=os.path.expanduser('~/.local/share/semio/');m,D,N=sys.argv[1],S+sys.argv[2]+'/',int(sys.argv[3]);os.makedirs(D+'tree',exist_ok=True);env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'};lock=threading.Lock();say=lambda *a:print(time.strftime('%H:%M:%S'),*a,flush=True)
F={}
for w in sys.argv[4:]: F.update(json.load(open(S+w))['files'])
def done():
    d=set()
    for f in glob.glob(S+m+'-unpublished-*/manifest.tsv'):
        for l in open(f,encoding='utf-8').read().split('\n')[1:]:
            c=l.split('\t')
            if len(c)>6 and c[1]!='-': d.add(c[0])
    return d
rank=lambda p:0 if '📕️norm' in p else 1 if '🏙️bim' in p else 3 if '🎫️tickets' in p else 2
if not os.path.exists(D+'manifest.tsv'): open(D+'manifest.tsv','w').write('path\tsha256\tbytes\tmtime_ms\tsha256_live\tclass\tstate\n')
have=done();todo=sorted((p for p in F if p not in have and F[p][0]<=1048576 and '/⚡️cache/' not in p),key=lambda p:(rank(p),-F[p][0]));say(len(todo),'files',round(sum(F[p][0] for p in todo)/1e6,1),'MB');bad={};n=[0]
def take():
    with lock:
        global have
        c=[];w=0
        while todo and len(c)<200 and (not c or w+F[todo[0]][0]<2_950_000): p=todo.pop(0);c.append(p);w+=F[p][0]
        return c
def run():
    while True:
        c=take()
        if not c: return
        while [n for n in ('quiet','quiet-'+'g1-'+m) if os.path.exists(os.path.expanduser('~/.local/share/semio/hub-slots/')+n)]: say('waits: quiet is set');time.sleep(5)
        try:
            t=subprocess.run(['repo','fleet','mesh','call','g1-'+m,'read','--input=-','--json','--language=en'],input=json.dumps({'paths':c},ensure_ascii=False).encode(),capture_output=True,timeout=200,env=env,cwd='/Users/ueli/Documents/semio').stdout.decode();R=json.JSONDecoder().raw_decode(t[t.index('{"'):])[0]['result']['rows']
        except Exception as e:
            say('again:',type(e).__name__)
            with lock:
                for p in c: bad[p]=bad.get(p,0)+1
                todo.extend(p for p in c if bad[p]<5)
            time.sleep(3);continue
        got=set();rows=[]
        for r in R:
            p=r['path'];got.add(p)
            if 'base64' not in r: rows.append((p,'-',F.get(p,[0,0])[0],0,'-','-','refused:'+str(r.get('error'))[:60]));continue
            b=base64.b64decode(r['base64']);h=hashlib.sha256(b).hexdigest()
            if h!=r['sha256']: got.discard(p);continue
            f=D+'tree/'+p;os.makedirs(os.path.dirname(f),exist_ok=True);open(f+'.part','wb').write(b);os.replace(f+'.part',f)
            l='/Users/ueli/Documents/semio/'+p;v=hashlib.sha256(open(l,'rb').read()).hexdigest() if os.path.isfile(l) else '-'
            if v!=h: rows.append((p,h,len(b),int(r['mtimeMs']),v,'only-there' if v=='-' else 'live-other','saved'))
            else: rows.append((p,h,len(b),int(r['mtimeMs']),v,'same','-'))
        with lock:
            open(D+'manifest.tsv','a',encoding='utf-8').writelines('\t'.join(map(str,r))+'\n' for r in rows);n[0]+=len(got);d=done();todo[:]=[p for p in todo if p not in d]+[p for p in c if p not in got];say(n[0],'read,',len(todo),'left')
T=[threading.Thread(target=run) for _ in range(N)];[t.start() for t in T];[t.join() for t in T];say('end',n[0],'read; never answered:',[p for p in bad if bad[p]>=5][:3])
