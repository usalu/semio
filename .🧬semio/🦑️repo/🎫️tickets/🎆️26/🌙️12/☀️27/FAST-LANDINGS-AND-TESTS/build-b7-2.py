"""🧱️ Builds b7-2-source-stage: b7-source-stage on top of live plus 5a8 plus round-record-stage. Every file is merged three-way against the base b7 recorded; conflicts are listed and stop the build, except the landing flow, whose one block is put together from both. Usage: python3 -I build-b7-2.py"""
import hashlib,json,os,shutil,subprocess,sys,tempfile
S=os.path.expanduser('~/.local/share/semio/');R='/Users/ueli/Documents/semio/';O=S+'b7-2-source-stage/';low=['round-record-5a8-stage','5a8-1-stage']
F='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧭️flow/🟦️.ts'
rd=lambda p:open(p,'rb').read() if os.path.isfile(p) else None
sha=lambda b:None if b is None else hashlib.sha256(b).hexdigest()
def now(p):
    for s in low:
        b=rd(S+s+'/tree/'+p)
        if b is not None: return b
    return rd(R+p)
def merge(o,b,t,flags=()):
    with tempfile.TemporaryDirectory() as d:
        for k,v in(('o',o),('b',b),('t',t)): open(d+'/'+k,'wb').write(v)
        r=subprocess.run(['git','merge-file','-p',*flags,d+'/o',d+'/b',d+'/t'],capture_output=True)
    return r.returncode,r.stdout
d=json.load(open(S+'b7-source-stage/stage.json'));bases,tree,bad,moved={},{},[],[]
for p,h in d['bases'].items():
    o,b,t=now(p),(rd(S+'b7-source-stage/base/'+h) if h else None),rd(S+'b7-source-stage/tree/'+p);bases[p]=o
    if sha(o)==h: tree[p]=t;continue
    if t is None: bad.append(('deleted in b7, moved below',p));continue
    if o==t: tree[p]=t;moved.append(('equal already',p));continue
    if o is None or b is None: bad.append(('no original',p));continue
    c,m=merge(o,b,t)
    if c==0: tree[p]=m;moved.append(('merged',p))
    else: bad.append((f'{c} conflicts',p));tree[p]=merge(o,b,t,['--diff3'])[1]
for k,p in moved: print(k,p.split('🔨️modules/',1)[-1][-90:])
print('conflicts:',[(k,p.split('🔨️modules/',1)[-1][-100:]) for k,p in bad])
if '--write' in sys.argv:
    import re
    assert [p for _,p in bad]==[F],bad
    f=tree[F].decode();m=re.findall(r'<<<<<<< [^\n]*\n(.*?)\|\|\|\|\|\|\| [^\n]*\n.*?=======\n(.*?)>>>>>>> [^\n]*\n',f,re.S);assert len(m)==1
    k=m[0][0]
    for x,y in (('process.env,affected,reading:','process.env,affected,...ports.journalMark?{journal:ports.journalMark}:{},reading:'),('{...ports,affected,notice,deferred},limits)','{...ports,affected,notice,deferred,repeated},limits)')):
        assert k.count(x)==1,x;k=k.replace(x,y)
    tree[F]=re.sub(r'<<<<<<< [^\n]*\n.*?>>>>>>> [^\n]*\n',lambda _:k,f,flags=re.S).encode();assert b'<<<<<<<' not in tree[F]
    assert not os.path.exists(O),'b7-2-source-stage exists and carries later repairs (ready schema 546252e1, degraded probe test cb11b780); use rebase-stages.py';os.makedirs(O+'base');dele=[]
    for p,o in bases.items():
        if o is not None: open(O+'base/'+sha(o),'wb').write(o)
        if tree.get(p) is None: dele.append(p);continue
        if p.endswith('.json'): json.loads(tree[p])
        os.makedirs(os.path.dirname(O+'tree/'+p),exist_ok=True);open(O+'tree/'+p,'wb').write(tree[p])
    json.dump({**{k:v for k,v in d.items() if k not in('bases','id','after','deletes')},"id":"b7-2-source-stage","after":[low[0]],"bases":{p:sha(o) for p,o in bases.items()},"deletes":sorted(set(d.get('deletes',[])))},open(O+'stage.json','w'),ensure_ascii=False,indent=2);print('written',len(bases),'deletes',len(d.get('deletes',[])))
json.dump({p:0 for _,p in bad},open('/private/tmp/claude-501/s/543783218155/scratchpad/b7bad.json','w'),ensure_ascii=False)
os.makedirs('/private/tmp/claude-501/s/543783218155/scratchpad/b7c',exist_ok=True)
for i,(k,p) in enumerate(bad):
    if tree.get(p): open(f'/private/tmp/claude-501/s/543783218155/scratchpad/b7c/{i}','wb').write(tree[p])
