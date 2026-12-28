"""🌱️ Second repair of machine-guard-2-stage: folders the test process made are its own, and the extraction test names its stand-in for `systemctl`. `--built`: called by the builder, whose sources already hold probe and test."""
import hashlib,json,os,sys
R='/Users/ueli/Documents/semio/';T=R+'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/';S=os.path.expanduser('~/.local/share/semio/machine-guard-2-stage/')
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/';U=B+'🧪️tests/🧯️machine-commands/'
X='🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🥾️provision/🧪️tests/🟦️extraction.ts'
FENCE=[(' const protectedDirectories=',' const made=[...own];\n /** 🌱️ Keeps the temporary folders this process made: they are its own, wherever they lie. */\n const kept=path=>{made.push(String(path));return path;};\n const protectedDirectories='),
 ('if(error)throw error;return original.apply(this,args);});\n  wrap(fs,name,','if(error)throw error;const result=original.apply(this,args);return name==="mkdtemp"?kept(result):result;});\n  wrap(fs,name,'),
 ('return error?Promise.reject(error):original.apply(this,args);});\n }','return error?Promise.reject(error):name==="mkdtemp"?original.apply(this,args).then(kept):original.apply(this,args);});\n }'),
 ('["spawn","spawnSync","exec","execSync","execFile","execFileSync","fork"],checkouts,own);','["spawn","spawnSync","exec","execSync","execFile","execFileSync","fork"],checkouts,made);'),
 ('guardStartsV1(stores,Bun,["spawn","spawnSync"],checkouts,own);','guardStartsV1(stores,Bun,["spawn","spawnSync"],checkouts,made);')]
PROBE=[('import {readFileSync} from "node:fs";','import {mkdtempSync,readFileSync,rmSync} from "node:fs";'),
 ('process.stdout.write(JSON.stringify(out));','const made=mkdtempSync("/tmp/made-");\nout.made=[];\nfor(const folder of[made,made+"-not-made"])out.made.push(await attempt(()=>ways.spawnSync(["hdiutil","create","-size","1m",folder+"/image.dmg"])));\nrmSync(made,{recursive:true,force:true});\nprocess.stdout.write(JSON.stringify(out));')]
TEST=[('as {cases:string[];ways:string[]}','as {cases:string[];ways:string[];made:string[]}'),
 ('  expect(answer.ways.map(said),','  expect(answer.made.map(said),answer.made.join("\\n")).toEqual([false,true]);\n  expect(answer.ways.map(said),')]
EXTRACTION=[('WORKER_HOME=/home/probe\n${region("🔎️Json")}','WORKER_HOME=/home/probe\nsystemctl(){ :; }\n${region("🔎️Json")}')]
stage=json.load(open(S+'stage.json'))
def one(t,pairs,where):
    for a,b in pairs:
        assert t.count(a)==1,(where,a[:70],t.count(a));t=t.replace(a,b)
    return t
out={}
BUILT='--built' in sys.argv
for path,pairs in ((B+'🚧️fence/🟨️.mjs',FENCE),)+(() if BUILT else ((U+'🔬️probe.mjs',PROBE),(U+'🟦️.test.ts',TEST))):
    out[path]=one(open(S+'tree/'+path,encoding='utf8').read(),pairs,path[-30:])
assert X not in stage['bases']
data=open(R+X,'rb').read();h=hashlib.sha256(data).hexdigest();open(S+'base/'+h,'wb').write(data);stage['bases'][X]=h
out[X]=one(data.decode(),EXTRACTION,'extraction')
for path,text in out.items():
    os.makedirs(os.path.dirname(S+'tree/'+path),exist_ok=True);open(S+'tree/'+path,'w',encoding='utf8').write(text)
json.dump(stage,open(S+'stage.json','w'),ensure_ascii=False,indent=2)
print(len(out),'files;',len(stage['bases']),'in the stage')
