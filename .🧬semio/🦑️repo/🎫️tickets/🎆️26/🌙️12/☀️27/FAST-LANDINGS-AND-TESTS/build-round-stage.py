"""🧱️ Builds round-record-stage on live: overlay-record-stage and rust-graph-stage (made on b7) as one; the two files of b7 are moved below it."""
import hashlib,json,os,shutil,subprocess,tempfile
S=os.path.expanduser('~/.local/share/semio/');R='/Users/ueli/Documents/semio/';O=S+'round-record-stage/'
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/';F=B+'🚉️land/🧭️flow/🟦️.ts';T=B+'🔬️test-file/📖️texts/🔣️.json'
rd=lambda p:open(p,'rb').read() if os.path.isfile(p) else None
sha=lambda b:hashlib.sha256(b).hexdigest()
a,b=(json.load(open(S+n+'/stage.json')) for n in('overlay-record-stage','rust-graph-stage'))
shutil.rmtree(O,ignore_errors=True);os.makedirs(O+'base');bases={}
def put(p,new):
    old=rd(R+p);os.makedirs(os.path.dirname(O+'tree/'+p),exist_ok=True);open(O+'tree/'+p,'wb').write(new);bases[p]=sha(old) if old is not None else None
    if old is not None: open(O+'base/'+sha(old),'wb').write(old)
for n,d in(('overlay-record-stage',a),('rust-graph-stage',b)):
    for p,h in d['bases'].items():
        if p in(F,T): continue
        assert (rd(R+p) is None)==(h is None) and (h is None or sha(rd(R+p))==h),'live moved: '+p
        put(p,rd(S+n+'/tree/'+p))
with tempfile.TemporaryDirectory() as t:
    for k,v in(('o',rd(R+T)),('b',rd(S+'rust-graph-stage/base/'+b['bases'][T])),('t',rd(S+'rust-graph-stage/tree/'+T))): open(t+'/'+k,'wb').write(v)
    m=subprocess.run(['git','merge-file','-p',t+'/o',t+'/b',t+'/t'],capture_output=True)
assert m.returncode==0;json.loads(m.stdout);put(T,m.stdout)
t=rd(S+'overlay-record-stage/tree/'+F).decode()
def one(x,y):
    global t
    assert t.count(x)==1,x[:80];t=t.replace(x,y)
i=t.index('import {landAdmitV1');t=t[:i]+'import {landGraphRoundV1,landSelectAffectedV1,landSourceProgressV1} from "../🕸️round/🟦️.ts";\n'+t[i:]
one('''   const affected:typeof landAffectedTestsV1=asked=>selection??=(async()=>(ports.affected??landAffectedTestsV1)(asked))();
   const recorded=await landChangesetSnapshotV1({root,overlay,changeset,cacheDirectory,limits,environment:request.environment??process.env,affected});
   gates=await landRunGatesV1({root,overlay,cacheDirectory,changeset,language,bench:request.options.bench,...scope?{scope}:{}},{...ports,affected,notice,deferred},limits);
   memo={...recorded,rows:gates};
''','''   const affected:typeof landAffectedTestsV1=asked=>selection??=(async()=>ports.affected?ports.affected(asked):landSelectAffectedV1(asked,{language,notice}))();
   await landGraphRoundV1({root,overlay,changeset,limits,environment:request.environment??process.env,language,notice,...ports.signal?{signal:ports.signal}:{}},async()=>{
    const recorded=await landChangesetSnapshotV1({root,overlay,changeset,cacheDirectory,limits,environment:request.environment??process.env,affected,reading:{...ports.signal?{signal:ports.signal}:{},tick:landSourceProgressV1({language,notice})}});
    gates=await landRunGatesV1({root,overlay,cacheDirectory,changeset,language,bench:request.options.bench,...scope?{scope}:{}},{...ports,affected,notice,deferred},limits);
    memo={...recorded,rows:gates};
   });
''')
put(F,t.encode())
json.dump({"version":1,"id":"round-record-stage","lane":"agent","title":"Crate graph without tree walks; cancelled landings keep their overlay record","after":[],"bases":bases,"deletes":[]},open(O+'stage.json','w'),ensure_ascii=False,indent=2)
print(len(bases),'files')
