"""🔗️ Joins mesh gate 41 with the service home rule, and builds the check form that adds the healer stage it needs first and the kernel guard. Run again after any landing that touches one of these files: it takes live as it stands."""
import json,os,hashlib,shutil,subprocess,tempfile
R='/Users/ueli/Documents/semio/';S=os.path.expanduser('~/.local/share/semio/');G='/Users/Shared/semio-store/v1/blobs/'
A=S+'mesh-41-stage/';H=S+'service-home-mesh-stage/';O=S+'mesh-41-joined-stage/'
rd=lambda p:open(p,'rb').read() if os.path.isfile(p) else None
sha=lambda b:hashlib.sha256(b).hexdigest()
a=json.load(open(A+'stage.json'));h=json.load(open(H+'stage.json'));bases={}
def merge(mine,base,theirs):
    fs=[]
    for x in(mine,base,theirs):
        f=tempfile.NamedTemporaryFile(delete=False);f.write(x);f.close();fs.append(f.name)
    r=subprocess.run(['git','merge-file','-p',*fs],capture_output=True,cwd='/');[os.unlink(f) for f in fs];return r.returncode,r.stdout
for p in sorted(set(a['bases'])|set(h['bases'])):
    live=rd(R+p);cur=live
    for root,b in((A,a['bases']),(H,h['bases'])):
        if p not in b: continue
        t=rd(root+'tree/'+p);bs=b[p]
        base=live if (live is not None and bs==sha(live)) else (rd(G+bs[:2]+'/'+bs) if bs else b'')
        if cur==base or base is None and p.endswith('healer/🟨️.mjs') or cur is None: 
            if base is None: print('NO BASE, stage text taken',p[-60:])
            cur=t;continue
        if base is None: print('NO BASE',p);continue
        rc,out=merge(cur,base,t);print('merge',rc,p[-70:]);cur=out
    os.makedirs(os.path.dirname(O+'tree/'+p),exist_ok=True);open(O+'tree/'+p,'wb').write(cur);bases[p]=sha(live) if live is not None else None
K=S+'kernel-guard-stage/';k=json.load(open(K+'stage.json'))['bases'];t=next(p for p in k if p.endswith('mesh/🧪️tests/🟦️.ts'))
if sha(rd(R+t))==k[t]:
    rc,out=merge(rd(O+'tree/'+t),rd(R+t),rd(K+'tree/'+t));print('kernel guard main test merge',rc);open(O+'tree/'+t,'wb').write(out)
Z=S+'rust-folder-not-whole-on-41-stage/';W=S+'mesh-41-join-bases/tree/'
for p in json.load(open(Z+'stage.json'))['bases']:
    rc,out=merge(rd(O+'tree/'+p),rd(W+p),rd(Z+'tree/'+p));print('rust folder merge',rc,p[-50:]);open(O+'tree/'+p,'wb').write(out)
m=next(p for p in bases if p.endswith('🚨️emergency/🧪️tests/🟦️.ts'));text=open(O+'tree/'+m).read();old='emergency:{signal:()=>false,umount:()=>false,table:()=>null}'
if text.count(old)==1: open(O+'tree/'+m,'w').write(text.replace(old,'emergency:{signal:()=>false,umount:()=>false,table:()=>null,attachments:()=>[]}'));print('stand-in for attachments set')
g=next(p for p in bases if p.endswith('🔢️gate-text.json'))
bun=os.path.expanduser('~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun')
row=subprocess.run([bun,os.path.dirname(os.path.abspath(__file__))+'/gate-text-sha.ts',O.rstrip('/'),'41'],capture_output=True,text=True,check=True).stdout
open(O+'tree/'+g,'w').write(row);print('gate text recorded',row.strip())
PIN={"mesh.mjs#meshPausedHealV1":"value","mesh.mjs#meshPressureV1":"value","mesh.mjs#meshServiceRefusalV1":"value","🏠️account/🟨️.mjs#accountHomeV1":"value","🏠️account/🟨️.mjs#changesServiceV1":"value","🏠️account/🟨️.mjs#foreignServiceRefusalV1":"nothing"}
e=os.path.dirname(os.path.dirname(g))+'/🧫️fixtures/🛰️ensure.json';live=rd(R+e);text=live.decode()
for old,new in((40,42),(39,41),(38,40)): text=text.replace('"installedVersion": %d'%old,'"installedVersion": @%d'%new)
text=text.replace('"installedVersion": @','"installedVersion": ');json.loads(text)
os.makedirs(os.path.dirname(O+'tree/'+e),exist_ok=True);open(O+'tree/'+e,'w').write(text);bases[e]=sha(live)
if PIN:
    c=next(p for p in bases if p.endswith('📦️calls.json'));text=rd(O+'tree/'+c).decode();d=json.loads(text);d['expected']=dict(sorted({**d['expected'],**PIN}.items()));open(O+'tree/'+c,'w').write(json.dumps(d,ensure_ascii=False,indent=1)+'\n')
# --- ADDED 29 December (gate-41-red-cases.md): three test texts, in the joined main test, so the check form carries them too. Each text must be found once, else the join stops.
y=next(p for p in bases if p.endswith('mesh/🧪️tests/🟦️.ts'));main=open(O+'tree/'+y,encoding='utf-8').read()
def turn(text,old,new):
    assert text.count(old)==1,('red cases: not found once',old[:90],text.count(old));return text.replace(old,new)
# 2: the invented launchctl is let through the command guard by its own port, only for enable and bootstrap and only while its folder leads PATH
lo=main.index('test("restart-replica loads the replica agent again');hi=main.index('\n});\n',lo);case=main[lo:hi]
case=turn(case,' process.env["PATH"]=`${bin}:${path}`;\n try{\n',' const stubbed=(program:string,args:readonly string[])=>program==="launchctl"&&(args[0]==="enable"||args[0]==="bootstrap")&&(process.env["PATH"]??"").split(delimiter)[0]===bin;\n process.env["PATH"]=`${bin}:${path}`;\n try{await meshPermitV1(stubbed,async()=>{\n')
case=turn(case,' }finally{process.env["PATH"]=path;}',' });}finally{process.env["PATH"]=path;}')
main=main[:lo]+case+main[hi:]
# 3: the case with a real sshd stays a visible skip unless switched on (banned-tests.md: "the skipped case stays skipped")
main=turn(main,'test("end to end over a real sshd:','test.skipIf(process.env["SEMIO_REAL_SSHD_TESTS"]!=="1")("end to end over a real sshd:')
# 4: the rule of retained-births: a `birth-` folder with content waits and is then kept for a person; a `-stranded-` folder of a derived partition goes after 24 hours
lo=main.index('test("collect removes quiet unmounted retired birth partitions');hi=main.index('\n});\n',lo);case=main[lo:hi]
case=turn(case,'collect removes quiet unmounted retired birth partitions below the reclaim trigger and keeps young, mounted and foreign ones','collect removes a set-aside partition that can be made again after 24 hours and keeps birth, young, mounted and foreign ones')
case=turn(case,' const gone=put("birth-aaaa",5),',' const moved=`l-stranded-${Date.now()-25*3_600_000}`,born=put("birth-aaaa",25),gone=put(moved,25),')
case=turn(case,'emergency:{open:()=>null},detach:()=>true};','emergency:{open:()=>null},use:()=>({state:"free"}),detach:()=>true};')
case=turn(case,'[gone,young,mounted,live,foreign].map(path=>existsSync(path))).toEqual([false,true,true,true,true]);','[gone,born,young,mounted,live,foreign].map(path=>existsSync(path))).toEqual([false,true,true,true,true,true]);')
case=turn(case,'.toEqual(["birth-aaaa"]);','.toEqual([moved]);')
case=turn(case,'.toEqual(["birth-bbbb","birth-cccc"]);','.toEqual(["birth-aaaa","birth-bbbb","birth-cccc"]);')
main=main[:lo]+case+main[hi:]
open(O+'tree/'+y,'w',encoding='utf-8').write(main);print('three red cases adapted')
json.dump({"version":1,"id":"mesh-41-joined","lane":"agent","title":"Mesh gate 41, joined with the service home rule; waits for the main session's reading","bases":bases,"deletes":a['deletes']},open(O+'stage.json','w'),ensure_ascii=False,indent=1);print(len(bases),'files')

C=S+'mesh-41-CHECK-ONLY-stage/';N=S+'healer-check-before-replace-stage/';n=json.load(open(N+'stage.json'))['bases'];cb=dict(bases)
if os.path.isdir(C): shutil.rmtree(C)
shutil.copytree(O+'tree',C+'tree')
for root,b in((N,n),(K,k)):
    for p,v in b.items():
        if p in cb: continue
        if rd(R+p)==rd(root+'tree/'+p): continue
        os.makedirs(os.path.dirname(C+'tree/'+p),exist_ok=True);shutil.copyfile(root+'tree/'+p,C+'tree/'+p);cb[p]=v
        if (sha(rd(R+p)) if rd(R+p) is not None else None)!=v: print('BASE OLD',p[-70:])
# --- ADDED 29 December (gate-41-red-cases.md, case 1): the check form holds no entry-guard-stage; the adopted-seal case copies its gate-restore, so that one file comes along as a fixture. Never in the joined stage.
g1=next(p for p in json.load(open(S+'entry-guard-stage/stage.json'))['bases'] if p.endswith('🩹️gate-restore/🟨️.mjs'))
if rd(R+g1) is None:
    os.makedirs(os.path.dirname(C+'tree/'+g1),exist_ok=True);shutil.copyfile(S+'entry-guard-stage/tree/'+g1,C+'tree/'+g1);cb[g1]=None
json.dump({"version":1,"id":"mesh-41-CHECK-ONLY","lane":"agent","title":"Check only, never land: gate 41 joined + healer check + kernel guard","bases":cb,"deletes":[]},open(C+'stage.json','w'),ensure_ascii=False,indent=1);print(len(cb),'files in the check form')
