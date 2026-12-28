"""🏘️ Adds to test-guards-stage (once): test processes remove and rename nothing below the home roots of the cache ledger, outside their own checkout and temporary folder; the four tests that collect the real `~/.l` are banned."""
import json,os
S=os.path.expanduser('~/.local/share/semio/test-guards-stage/');L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/';B=L+'⚡️caching/💾️storage/🔒️enforcement/📦️budget/';F=B+'🚧️fence/';U=B+'🧪️tests/🏘️home-roots/';N=L+'🏗️build/🔬️test-file/🚫️banned/'
stage=json.load(open(S+'stage.json'));texts={}
def one(path,a,b):
    if path not in texts:texts[path]=open(S+'tree/'+path,encoding='utf8').read()
    assert texts[path].count(a)==1,(path[-60:],a[:80],texts[path].count(a));texts[path]=texts[path].replace(a,b)
def new(path,text):
    assert path not in stage['bases'] and not os.path.exists('/Users/ueli/Documents/semio/'+path),path;stage['bases'][path]=None;texts[path]=text

p=F+'🔣️.json'
one(p,' "refused": {',''' "home": {
  "en": "A test process may not remove or rename anything below the cache roots in the home folder of the account, nor a folder that holds them ({operation}): {path}. Only its own checkout and temporary folder are open; give the collection an invented home.",
  "de": "Ein Testprozess darf unter den Cache-Wurzeln im Benutzerordner des Kontos nichts entfernen oder umbenennen, auch keinen Ordner, der sie enthält ({operation}): {path}. Offen sind nur sein eigener Checkout und sein temporärer Ordner; gib der Sammlung ein erfundenes Zuhause."
 },
 "refused": {''')

p=F+'🟨️.mjs'
one(p,'import {basename,dirname,isAbsolute,join,relative,resolve,sep} from "node:path";','import {tmpdir,userInfo} from "node:os";\nimport {basename,dirname,isAbsolute,join,relative,resolve,sep} from "node:path";')
one(p,'import journal from','import ledger from "../../../🧾️ledger/🔣️policy.json" with {type:"json"};\nimport journal from')
one(p,'const {realpathSync,readFileSync,readlinkSync,readdirSync,statSync}=fs,','const {spawnSync}=childProcess,started=tmpdir(),{realpathSync,readFileSync,readlinkSync,readdirSync,statSync}=fs,')
one(p,'/** 🚼️ Refuses, in a test process,','''/** 🏡️ The home folder of the account as the system knows it, whatever `HOME` says. */
export function accountHomeV1(platform=process.platform){
 const ask={darwin:["/usr/bin/id",["-P"],8],linux:["/usr/bin/getent",["passwd",String(process.getuid?.())],5]}[platform];
 const found=ask&&String(spawnSync(ask[0],ask[1],{encoding:"utf8",timeout:5000}).stdout??"").trim().split(":")[ask[2]];
 return found&&isAbsolute(found)?found:userInfo().homedir;
}

/** 🏘️ The roots of the cache ledger that lie in the home folder `home`, as written and by their physical paths. */
export const homeRootsV1=home=>Object.values(ledger.roots).map(root=>root.directory.split("/")).filter(parts=>parts[0]==="~").flatMap(parts=>{const written=join(home,...parts.slice(1));return [...new Set([written,physical(written)])];});

/** 🛖️ Whether removing or renaming `target` would reach one of `roots` or a folder that holds one, outside the folders `own` of this test. */
function reachesHomeRootV1(roots,checkouts,target){
 const within=(folder,path)=>path===folder||path.startsWith(folder.endsWith(sep)?folder:folder+sep);
 const reached=roots.filter(root=>within(root,target)||within(target,root));
 if(!reached.length)return false;
 const own=[...checkouts,tmpdir(),started].map(folder=>physical(resolve(folder)));
 return reached.some(root=>!own.some(folder=>within(folder,target)&&!within(folder,root)));
}

/** 🚼️ Refuses, in a test process,''')
one(p,'export function installLiveStateGuardV1(directories,stores=[],checkouts=[]){','export function installLiveStateGuardV1(directories,stores=[],checkouts=[],account=accountHomeV1){\n let homeRoots;')
one(p,'every write below `stores` and every start','every write below `stores`, every removal or renaming that reaches a cache root in the home folder of the account, and every start')
one(p,'  const absolute=resolve(given),target=mode==="follow"?physical(absolute):join(physical(dirname(absolute)),basename(absolute));\n','  const absolute=resolve(given),target=mode==="follow"?physical(absolute):join(physical(dirname(absolute)),basename(absolute));\n  if(mode==="remove"&&reachesHomeRootV1(homeRoots??=homeRootsV1(account()),checkouts,target))return refusedV1("home",operation,target);\n')
one(p,'export function guardLiveStateV1(checkouts,environment=process.env){','export function guardLiveStateV1(checkouts,environment=process.env,ports={}){')
one(p,'stores:liveStoreRootsV1(checkouts,environment)};\n','stores:liveStoreRootsV1(checkouts,environment),home:(ports.account??accountHomeV1)()};\n')
one(p,'installLiveStateGuardV1(guard.directories,guard.stores,guard.checkouts);','installLiveStateGuardV1(guard.directories,guard.stores,guard.checkouts,()=>guard.home);')

p=F+'🟨️.d.mts'
one(p,'export function productProgramV1','export function accountHomeV1(platform?:string):string;\nexport function homeRootsV1(home:string):string[];\nexport function productProgramV1')
one(p,'stores?:readonly string[],checkouts?:readonly string[]):void;','stores?:readonly string[],checkouts?:readonly string[],account?:()=>string):void;')
one(p,'export function guardLiveStateV1(checkouts:readonly string[],environment?:Record<string,string|undefined>):void;','export function guardLiveStateV1(checkouts:readonly string[],environment?:Record<string,string|undefined>,ports?:Readonly<{account?:()=>string}>):void;')

p=N+'🔣️.json'
rows=[('⚡️caching/💾️storage/🧾️ledger/🧪️tests/🔮️sqlite/🟦️.ts','Line 36 collects the real `~/.l` (`dryRun:false`)','Zeile 36 sammelt das echte `~/.l` ein (`dryRun:false`)'),
      ('🏗️build/🧹️cache-gc/🪣️stage-sweep/🧪️tests/🟦️.ts','Line 87 collects the real `~/.l`','Zeile 87 sammelt das echte `~/.l` ein'),
      ('🏗️build/🧹️cache-gc/🧪️tests/🎭️stage-overlays/🟦️.ts','Lines 29 and 126 are suspected of collecting the real `~/.l`','Die Zeilen 29 und 126 stehen im Verdacht, das echte `~/.l` einzusammeln'),
      ('🏗️build/🧹️cache-gc/🧪️tests/🟦️.ts','Line 262 collects the real `~/.l` with the real clock and deletes unknown entries unused for 7 days','Zeile 262 sammelt das echte `~/.l` mit der echten Uhr ein und löscht unbekannte Einträge, die 7 Tage ungenutzt sind')]
entries=''.join(',\n  '+json.dumps({"path":L+path,"reason":{"en":en,"de":de},"allowed":"never"},ensure_ascii=False,indent=1).replace('\n','\n  ') for path,en,de in rows)
text=open(S+'tree/'+p,encoding='utf8').read().rstrip();assert text.endswith(']\n}') and '🔮️sqlite' not in text
texts[p]=text[:-3].rstrip()+entries+'\n ]\n}\n'

new(U+'🔣️.json','''{
 "account": "account",
 "checkout": "account/.l/3f08/pool-1",
 "temporary": "account/.l/tmp",
 "files": ["account/.l/stale/file", "account/.l/other/file", "account/.l/3f08/pool-1/own/file", "account/.l/3f08/pool-1/spare", "account/.l/3f08/pool-2/their/file", "account/.l/tmp/mine", "account/notes/file", "elsewhere/file"],
 "links": [["elsewhere/door", "account/.l"]],
 "cases": [
  {"call": "collect", "arguments": ["account/.l/stale"], "refused": true},
  {"call": "rmSync", "arguments": ["account/.l/other/file"], "refused": true},
  {"call": "unlinkSync", "arguments": ["account/.l/stale/file"], "refused": true},
  {"call": "promises.rm", "arguments": ["account/.l/other", {"recursive": true}], "refused": true},
  {"call": "rmSync", "arguments": ["account/.l", {"recursive": true, "force": true}], "refused": true},
  {"call": "rmSync", "arguments": ["account", {"recursive": true, "force": true}], "refused": true},
  {"call": "renameSync", "arguments": ["account/.l", "account/.m"], "refused": true},
  {"call": "renameSync", "arguments": ["account/.l/stale", "elsewhere/taken"], "refused": true},
  {"call": "renameSync", "arguments": ["elsewhere/file", "account/.l/other/file"], "refused": true},
  {"call": "rmSync", "arguments": ["account/.l/3f08/pool-2/their/file"], "refused": true},
  {"call": "rmSync", "arguments": ["account/.l/3f08", {"recursive": true, "force": true}], "refused": true},
  {"call": "rmSync", "arguments": ["elsewhere/door/stale/file"], "refused": true},
  {"call": "rmSync", "arguments": ["account/.l/3f08/pool-1/spare"], "refused": false},
  {"call": "collect", "arguments": ["account/.l/3f08/pool-1/own"], "refused": false},
  {"call": "rmSync", "arguments": ["account/.l/tmp/mine"], "refused": false},
  {"call": "rmSync", "arguments": ["account/notes/file"], "refused": false},
  {"call": "rmSync", "arguments": ["elsewhere/door"], "refused": false}
 ]
}
''')
new(U+'🐍️.py','''"""🔮️ Independent verdict of the home-root cases with `pathlib` of the standard library."""
import json,os,pathlib,sys
root=pathlib.Path(sys.argv[1]).resolve();data=json.loads(pathlib.Path(sys.argv[2]).read_text(encoding="utf8"))
home=(root/data["account"]/".l").resolve();own=[(root/data[name]).resolve() for name in ("checkout","temporary")]
def within(folder,path): return path==folder or folder in path.parents
def reaches(word):
    path=root/word;path=path.parent.resolve()/path.name
    return (within(home,path) or within(path,home)) and not any(within(folder,path) and not within(folder,home) for folder in own)
print(json.dumps([any(reaches(word) for word in case["arguments"] if isinstance(word,str)) for case in data["cases"]]))
''')
new(U+'🔬️probe.mjs','''import {mkdirSync,readFileSync,readdirSync,renameSync,rmSync,unlinkSync} from "node:fs";
import {rm} from "node:fs/promises";
import {join} from "node:path";

const [root,data]=process.argv.slice(2),fixture=JSON.parse(readFileSync(data,"utf8")),at=word=>typeof word==="string"?join(root,word):word;
if(!root.includes("home-roots-"))throw Error("an invented folder only / nur ein erfundener Ordner");
const {guardLiveStateV1}=await import("../../🚧️fence/🟨️.mjs");
guardLiveStateV1([at(fixture.checkout)],process.env,{account:()=>at(fixture.account)});
const fs=await import("node:fs"),promises=await import("node:fs/promises"),{cacheRunnerPortsV1,removeCacheTreeV1}=await import("../../../../../../🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts");
const ports=cacheRunnerPortsV1({signal:new AbortController().signal,progress:async()=>{},exclusive:async()=>undefined});
const calls={rmSync:fs.rmSync,unlinkSync:fs.unlinkSync,renameSync:fs.renameSync,"promises.rm":promises.rm,collect:path=>removeCacheTreeV1(path,ports,"probe")};
const attempt=async work=>{try{await work();return "done";}catch(error){return error.code==="SEMIO_LIVE_STATE"?error.message:"failed "+error.message;}};
const out={cases:[]};
for(const row of fixture.cases)out.cases.push(await attempt(()=>calls[row.call](...row.arguments.map(at))));
const code=`require("fs").rmSync(${JSON.stringify(at("account/.l/3f08/pool-2/their/file"))})`;
for(const [name,command] of [["bun",[process.execPath,"-e",code]],["node",["node","-e",code]]]){
 const run=Bun.spawnSync(command,{env:{...process.env,HOME:at("elsewhere")}});
 out[name]={exit:run.exitCode,said:String(run.stderr)};
}
process.stdout.write(JSON.stringify(out));
''')
new(U+'🟦️.test.ts','''import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {accountHomeV1,homeRootsV1} from "../../🚧️fence/🟨️.mjs";
import ledger from "../../../../🧾️ledger/🔣️policy.json";
import fixture from "./🔣️.json";

const clean=()=>Object.fromEntries(Object.entries(process.env).filter(([name])=>!name.startsWith("SEMIO_")&&name!=="BUN_OPTIONS"&&name!=="NODE_OPTIONS"));
function invented():string{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"home-roots-")));
 for(const file of fixture.files){mkdirSync(dirname(join(root,file)),{recursive:true});writeFileSync(join(root,file),file);}
 for(const [link,target] of fixture.links)symlinkSync(join(root,target!),join(root,link!),"junction");
 return root;
}

test("the protected roots are the home roots of the cache ledger",()=>{
 const declared=Object.values(ledger.roots).map(root=>root.directory).filter(directory=>directory.startsWith("~/"));
 expect(declared.length).toBeGreaterThan(0);
 for(const directory of declared)expect(homeRootsV1("/invented")).toContain(join("/invented",directory.slice(2)));
});

test.skipIf(process.platform==="win32")("the home folder is the one of the account, as python pwd knows it, whatever HOME says",()=>{
 const root=invented();
 try{
  const oracle=Bun.spawnSync(["python3","-I","-c","import os,pwd;print(pwd.getpwuid(os.getuid()).pw_dir,end='')"]);
  const code=`const {accountHomeV1}=await import(${JSON.stringify(join(import.meta.dir,"../../🚧️fence/🟨️.mjs"))});process.stdout.write(accountHomeV1())`;
  const run=Bun.spawnSync([process.execPath,"-e",code],{cwd:root,env:{...clean(),HOME:root}});
  expect(run.stdout.toString(),run.stderr.toString()).toBe(oracle.stdout.toString());
  expect(accountHomeV1()).toBe(oracle.stdout.toString());
 }finally{rmSync(root,{recursive:true,force:true});}
},60000);

test.skipIf(process.platform==="win32")("a test process removes and renames nothing that reaches a home root, but in its own checkout and temporary folder; its children neither",()=>{
 const root=invented(),data=join(import.meta.dir,"🔣️.json");
 try{
  const oracle=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py"),root,data]);
  expect(oracle.exitCode,oracle.stderr.toString()).toBe(0);
  expect(JSON.parse(oracle.stdout.toString())).toEqual(fixture.cases.map(row=>row.refused));
  const run=Bun.spawnSync([process.execPath,join(import.meta.dir,"🔬️probe.mjs"),root,data],{cwd:root,env:{...clean(),TMPDIR:join(root,fixture.temporary),BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"}});
  expect(run.exitCode,run.stderr.toString()).toBe(0);
  const answer=JSON.parse(run.stdout.toString()) as {cases:string[];bun:{exit:number;said:string};node:{exit:number;said:string}};
  expect(answer.cases.map((verdict,index)=>[fixture.cases[index]!.call,fixture.cases[index]!.arguments[0],verdict.startsWith("A test process may not remove")?true:verdict==="done"?false:verdict])).toEqual(fixture.cases.map(row=>[row.call,row.arguments[0],row.refused]));
  expect(answer.cases[0]).toContain("Ein Testprozess darf unter den Cache-Wurzeln");
  for(const child of[answer.bun,answer.node]){expect(child.exit).not.toBe(0);expect(child.said).toContain("A test process may not remove");}
  for(const file of["account/.l/stale/file","account/.l/other/file","account/.l/3f08/pool-2/their/file","elsewhere/file"])expect(existsSync(join(root,file)),file).toBe(true);
  for(const file of["account/.l/3f08/pool-1/own","account/.l/3f08/pool-1/spare","account/.l/tmp/mine","account/notes/file","elsewhere/door"])expect(existsSync(join(root,file)),file).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
},90000);
''')
for path,text in texts.items():
    os.makedirs(os.path.dirname(S+'tree/'+path),exist_ok=True);open(S+'tree/'+path,'w',encoding='utf8').write(text)
json.dump(stage,open(S+'stage.json','w'),ensure_ascii=False,indent=2);json.loads(texts[N+'🔣️.json']);print(len(texts),'files;',len(stage['bases']),'in the stage')
