"""🧬️ Why a worker's sealed tool sets differ from the hub's: takes the file list of the hub's own current sets, lists the same folders on the worker, reads every file whose size is not live's (and those of equal size written there within the given hours), and names for each other text whether it is an older one of the fleet (the machine is behind), the newest one sent, or one nobody ever sent (changed there, not sent). Read only. The records of the worker itself are above the reading limit of 1 MiB. Usage: set-origin.py g1-m18 [hours=12]"""
import base64,collections,glob,hashlib,json,os,subprocess,sys,time
R='/Users/ueli/Documents/semio/';B='.🧬semio/🦑️repo/⚡️cache/implementation/';S='/Users/Shared/semio-store/v1/origins/';m=sys.argv[1];hours=float(sys.argv[2]) if len(sys.argv)>2 else 12;os.environ['SEMIO_REPO_SELF_REINSTALL']='off'
def call(verb,v):
    o=subprocess.run(['repo','fleet','mesh','call',m,verb,'--json','--language=en','--input=-'],input=json.dumps(v,ensure_ascii=False),capture_output=True,text=True,errors='replace',cwd=R,timeout=170).stdout
    return json.JSONDecoder().raw_decode(o[o.index('{"ok"'):])[0]['result']
F={}
for g in os.listdir(R+B):
    p=R+B+g+'/current.json'
    if os.path.exists(p):
        for r in json.load(open(R+B+g+'/'+json.load(open(p))['digest']+'.json'))['files']:F.setdefault(r['path'],set()).add(g)
D=sorted({os.path.dirname(p) for p in F});seen={};refused=0
for i in range(0,len(D),400):
    r=call('listing',{'dirs':D[i:i+400]})
    for row in r['rows']:
        if row.get('error'):refused+=1
        for e in row.get('entries') or []:
            if e[1]=='f':seen[(row['dir']+'/' if row['dir'] else '')+e[0]]=(e[2],e[3])
    if r.get('rest'):print('folders left out',len(r['rest']))
ask=[];lack=[]
for p in F:
    if not os.path.isfile(R+p):continue
    if p not in seen:lack.append(p)
    elif seen[p][0]!=os.path.getsize(R+p) or seen[p][1]/1000>time.time()-hours*3600:ask.append(p)
print(time.strftime('%T'),m,'files in the hub\'s sets',len(F),'folders',len(D),'refused',refused,'| not there',len(lack),'| to read',len(ask),flush=True)
sha={};todo=ask
while todo:
    r=call('read',{'paths':todo[:200]});left=set(r.get('rest') or [])
    for x in r['rows']:
        if x.get('sha256'):sha[x['path']]=(x['sha256'],x.get('mtimeMs'))
    todo=[p for p in todo[:200] if p in left]+todo[200:]
live=lambda p:hashlib.sha256(open(R+p,'rb').read()).hexdigest();diff={p:v for p,v in sha.items() if v[0]!=live(p)}
H=collections.defaultdict(list);names=set(diff)|set(lack)
for f in glob.glob(S+'*/segments/*.jsonl'):
    if '/._' in f:continue
    for l in open(f,'rb'):
        try:e=json.loads(l)
        except ValueError:continue
        if e.get('path') in names:H[e['path']].append((int(e['hlc'].split('-')[0])/1000,e.get('sha256'),f.split('/')[6]))
T=lambda t:time.strftime('%d %H:%M',time.localtime(t));K=collections.Counter();out=[]
for p,(s,mt) in diff.items():
    h=sorted(H[p]);hit=[x for x in h if x[1]==s];k='NEVER SENT' if not hit else 'the newest sent text' if h[-1][1]==s else 'older text of the fleet: behind'
    K[k]+=1;out.append((k,p,T(mt/1000),hit and (T(hit[-1][0]),hit[-1][2]),h and (T(h[-1][0]),h[-1][2]),len(F[p])))
print('other text than live',len(diff),dict(K))
for k,p,w,a,b,n in sorted(out)[:60]:print(k,'|',p[-105:],'| written there',w,'| its text sent',a,'| newest sent',b,'| in',n,'sets')
print('not there:');[print('  ',p[-110:],'newest sent',(lambda h:h and (T(h[-1][0]),h[-1][2]))(sorted(H[p]))) for p in lack[:12]]
