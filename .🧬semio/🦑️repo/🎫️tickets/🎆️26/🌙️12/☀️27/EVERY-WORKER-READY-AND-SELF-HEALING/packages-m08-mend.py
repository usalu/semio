"""🩹 Mends m08's packages after change-sets' four gates (`m08-packages-four-gates.md`): takes out the three files where live is right and what live has already, joins a moved base anew, and lets every file wait that needs a name which only a held-back (or by now waiting) file of m08 has, round after round. What goes out is moved to `waits/` in the package and named with its reason in `waits.json`. Usage: packages-m08-mend.py [--dry]"""
import collections,glob,hashlib,json,os,re,subprocess,sys,time
L=os.path.expanduser('~/.local/share/semio/');U=L+'unsealed-2026-12-29/';R='/Users/ueli/Documents/semio/';S='/Users/Shared/semio-store/v1/blobs/';dry='--dry' in sys.argv;h=lambda b:hashlib.sha256(b).hexdigest();rd=lambda f:open(f,'rb').read()
P={os.path.basename(d)[10:-6]:d for d in glob.glob(L+'m08-bring-*-stage') if os.path.isfile(d+'/stage.json') and not re.search('norm|tender',d)};J={n:json.load(open(d+'/stage.json')) for n,d in P.items()};W=collections.defaultdict(dict)
def out(n,p,why):
    W[n][p]=why
    if dry: return
    a=P[n]+'/tree/'+p;b=P[n]+'/waits/'+p;os.makedirs(os.path.dirname(b),exist_ok=True);os.replace(a,b);del J[n]['bases'][p]
for n,e in(('framework-process','🏃️process/🔒️leases/🟦️.ts'),('plugins','🗣️vocabulary/sheet-id.rs'),('plugins','🧳️retained/🧪️tests.ts')):
    m=[p for p in J[n]['bases'] if p.endswith(e)];print(n,e,'found',len(m));[out(n,p,'live is right (change-sets, four gates)') for p in m]
moved=[(n,p) for n in P for p,v in J[n]['bases'].items() if (h(rd(R+p)) if os.path.isfile(R+p) else None)!=v]
for n,p in moved:
    v=J[n]['bases'][p];a=P[n]+'/tree/'+p;l=rd(R+p) if os.path.isfile(R+p) else None;b=S+v[:2]+'/'+v if v else None
    if l is not None and l==rd(a): out(n,p,'live has it already');continue
    if 'catalog-live' in p and ('🌐️play/🧪️tests/scope' in p or 'norm.test.ts' in p): out(n,p,'landed with norm in another text, or the user is writing it on m08: the hourly copy brings the newest');continue
    if l is None or v is None: print('MOVED, new or gone',n,p[-90:]);continue
    r=subprocess.run(['git','merge-file','-p','--diff3',R+p,b,a],capture_output=True) if os.path.isfile(b) else None;print('moved base',n,p[-90:],'conflicts',r and r.returncode)
    if r and r.returncode==0 and not dry: open(a,'wb').write(r.stdout);J[n]['bases'][p]=h(l)
    elif r and r.returncode: out(n,p,'live went on, to be joined by hand')
LIVE=set(open(U+'live-words.txt').read().split('\n'));K=lambda t:set(re.findall(r'[A-Za-z_]\w{6,}',t,re.A));T=lambda f:open(f,errors='replace').read()
held={e['path']:e['text'] for e in json.load(open(U+'bring-m08/c.json')) if '🎫️tickets' not in e['path']};inp={p for n in P for p in J[n]['bases']};D=re.compile(r"(?:export\s+(?:default\s+)?(?:async\s+)?(?:const|let|function\*?|class|interface|type|enum)|pub(?:\([^)]*\))?\s+(?:async\s+|unsafe\s+|const\s+)*(?:fn|struct|enum|trait|type|mod|static|const))\s+([A-Za-z_]\w{6,})");FL={};LD=re.compile(r'(?:\b(?:fn|struct|enum|trait|type|mod|static|const|let|var|function|class|interface|macro_rules!)\s+(?:mut\s+)?|\bas\s+)([A-Za-z_]\w{6,})|[(,{]\s*(?:mut\s+)?([a-z_]\w{6,})\s*:')
def names(f):
    if f not in FL: FL[f]=(set(D.findall(T(f))),K(T(f))-{x for g in LD.findall(T(f)) for x in g if x})
    return FL[f]
code=('.rs','.ts','.tsx','.mjs');gone={p:f for p,f in held.items() if p not in inp and p.endswith(code) and os.path.isfile(f)};c=collections.Counter();wait={};livehas={}
rest={(n,p):P[n]+'/tree/'+p for n in P for p in J[n]['bases'] if p.endswith(code) and p not in W[n] and os.path.isfile(P[n]+'/tree/'+p)}
while True:
    own=set().union(*[names(f)[0] for f in rest.values()]);only=collections.defaultdict(set)
    for p,f in gone.items():
        if p not in livehas: livehas[p]=K(T(R+p)) if os.path.isfile(R+p) else set()
        for w in names(f)[0]-LIVE-own-livehas[p]: only[w].add(p)
    step={}
    for (n,p),f in rest.items():
        u=names(f)[1]&set(only)
        if u: step[(n,p)]=(sorted(u),sorted({q for w in u for q in only[w]}))
    if not step: break
    for (n,p),(u,g) in step.items():
        tt='test' if '🧪️tests' in p or '.test.' in p else 'SOURCE';c[(n,tt)]+=1;wait[p]=(u,g);print(tt,n,p[-80:],u[:3],'<-',[q[-50:] for q in g][:2]);gone[p]=(P[n]+('/tree/' if dry else '/waits/')+p);FL[gone[p]]=names(rest.pop((n,p)));out(n,p,'needs '+', '.join(u)+' from the held '+'; '.join(g))
    print('-- round',len(step))
print(time.strftime('%T'),dict(c))
if not dry:
    for n,d in P.items():
        json.dump(J[n],open(d+'/stage.json','w'),ensure_ascii=False,indent=1)
        if W[n]:
            f=d+'/waits.json';o=json.load(open(f)) if os.path.isfile(f) else {};o.update(W[n]);json.dump(o,open(f,'w'),ensure_ascii=False,indent=1)
    print({n:len(w) for n,w in W.items()})
