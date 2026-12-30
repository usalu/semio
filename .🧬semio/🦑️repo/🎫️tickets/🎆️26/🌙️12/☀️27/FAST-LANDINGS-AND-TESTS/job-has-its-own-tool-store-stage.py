"""🧰️ Builds `job-has-its-own-tool-store-stage`: the installed worker gives every job's copy a tool store of its own, seeded from the machine's, so nothing the copy runs reaches the real one by a path of the copy. After `test-copies-never-publish-stage`. Page section 15. Usage: python3 -I job-has-its-own-tool-store-stage.py"""
import os as _os;_os.environ['SEMIO_REPO_SELF_REINSTALL']='off'  # a direct call of repo may start its own reinstall on the hub (29 December)
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';H='/Users/ueli/.local/share/semio/';ID='job-has-its-own-tool-store-stage';S=H+ID+'/';FIRST='test-copies-never-publish-stage';SURVIVE='promotion-survives-an-edit-stage';HOLDS='publishing-holds-a-broken-file-stage'
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/';E=B+'🏛️sealed/';L=B+'🚉️land/';M=L+'🪟️overlay/🧰️tool-store/'
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base');bases={}
sha=lambda b:hashlib.sha256(b).hexdigest()
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
def new(p,t):assert not os.path.exists(R+p),p;bases[p]=None;put(p,t)
def current(p,chain):
    text=open(R+p,'rb').read()
    for stage in chain:
        held=H+stage+'/stage.json'
        if os.path.exists(held) and json.load(open(held,encoding='utf8'))['bases'].get(p)==sha(text):text=open(H+stage+'/tree/'+p,'rb').read()
    return text
def stop(p,what):
    shutil.rmtree(S,ignore_errors=True);raise SystemExit(f"{ID}: the text of {p} does not fit ({what}). Nothing was built: adjust the generator and run it again.")
def edit(p,*pairs):
    b=current(p,[FIRST,SURVIVE,HOLDS]);bases[p]=sha(b);open(S+'base/'+sha(b),'wb').write(b);t=b.decode()
    for a,c in pairs:
        if t.count(a)!=1:stop(p,f"{t.count(a)} matches of {a[:70]!r}")
        t=t.replace(a,c)
    put(p,t)
dumps=lambda v:json.dumps(v,ensure_ascii=False,indent=1)+'\n'

P=E+'🟦️.ts';held=current(P,[FIRST,SURVIVE,HOLDS]).decode()
start=held.index('/** 🚫️ Whether a process of `root` may only run stored tools');end=held.index('/** 🧼️ The environment of a job that runs')
edit(P,(held[start:end],'''/** 🌱️ The record of a store seeded for a copy: it names the checkout its snapshots were captured from. */
export const sealedSeedFileV1="seeded.json";
const seededSourceV1=(root:string,policy:SealedPolicyV1):string|undefined=>{
 try{const value=JSON.parse(readFileSync(join(sealedStoreDirectoryV1(root,policy),sealedSeedFileV1),"utf8")) as {source?:unknown};return typeof value.source==="string"?value.source:undefined;}catch{return undefined;}
};
/** 🚫️ Whether a process of `root` may only run stored tools: it was told so by name, its store was seeded for a copy, or it is a copy that reaches another checkout's store. */
export const sealedRunsStoredV1=(root:string,environment:Readonly<Record<string,string|undefined>>,policy:SealedPolicyV1=sealedPolicyV1):boolean=>sealedStoredJobV1(root,environment,policy)||seededSourceV1(root,policy)!==undefined||sealedCopyOfForeignStoreV1(root,policy);
/** 🏠️ Where the stored tools of `root` stand and which checkout captured them: a seeded store is the copy's own and names its source; a linked store belongs to the checkout it leads to; else both are `root`. */
export function sealedStoreSourceV1(root:string,policy:SealedPolicyV1=sealedPolicyV1):Readonly<{owner:string;source:string}>{
 const own=resolve(root),seeded=seededSourceV1(own,policy);
 if(seeded!==undefined)return{owner:own,source:resolve(seeded)};
 const parts=policy.cacheDirectory.split("/"),held=realpathSync(join(own,...parts)),suffix=sep+parts.join(sep),owner=held===join(realpathSync(root),...parts)||!held.endsWith(suffix)?own:held.slice(0,-suffix.length);
 return{owner,source:owner};
}
'''))

T_=E+'🚦️trampoline/🟦️.ts'
edit(T_,
('sealedRunsStoredV1,sealedStoreOwnerV1,','sealedRunsStoredV1,sealedStoreSourceV1,'),
(' let owner="",pin:string|undefined;\n',' let owner="",source="",pin:string|undefined;\n'),
('  owner=sealedStoreOwnerV1(root,policy);\n  const pointers=[entry,...kernels].map(path=>{const held=readSealedPointerV1(sealedEntryOfV1(owner,path,policy));',
 '  ({owner,source}=sealedStoreSourceV1(root,policy));\n  const pointers=[entry,...kernels].map(path=>{const held=readSealedPointerV1(sealedEntryOfV1(owner,path,policy,source));'),
('admission=acquirePartitionGroupV1(owner,entry,kernels,undefined,policy,owner,entryKernel);','admission=acquirePartitionGroupV1(owner,entry,kernels,undefined,policy,source,entryKernel);'),
('  const store=sealedEntryOfV1(owner,entry,policy),loader=readSealedLoaderV1(store,pointer);\n','  const store=sealedEntryOfV1(owner,entry,policy,source),loader=readSealedLoaderV1(store,pointer);\n'))

new(M+'🟦️.ts','''import {copyFileSync,constants,existsSync,lstatSync,mkdirSync,readFileSync,readdirSync,realpathSync,rmSync,statSync,unlinkSync,writeFileSync} from "node:fs";
import {dirname,join,resolve,sep} from "node:path";
import {sealedPolicyV1,sealedSeedFileV1,type SealedPolicyV1} from "../../../🏛️sealed/🟦️.ts";
import {partitionStoredV1} from "../../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts";
import {openSqliteSharedV1,retrySqliteBusyV1,type SqliteDatabaseV1} from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗃️sqlite/🟦️.ts";
import {landCloneTreeV1,landSymlinkV1} from "../🟦️.ts";

/** 🧷️ Makes the folders on the way to the store real folders of the copy: a link on the way is unlinked, never entered, and from there on the other members of every folder of the way stay reachable, folders as links and files as copies. */
function ownWayV1(root:string,overlay:string,parts:readonly string[]):string{
 let at=overlay,from=root,opened=false;
 parts.forEach((part,index)=>{
  at=join(at,part);from=join(from,part);
  const last=index===parts.length-1,held=lstatSync(at,{throwIfNoEntry:false});
  if(held?.isSymbolicLink()){unlinkSync(at);opened=true;}
  else if(last&&held!==undefined)rmSync(at,{recursive:true,force:true});
  mkdirSync(at,{recursive:true});
  if(!opened||last||!existsSync(from))return;
  for(const name of readdirSync(from)){
   if(name===parts[index+1])continue;
   const member=join(realpathSync(from),name),to=join(at,name);
   if(statSync(member).isDirectory())landSymlinkV1(member,to,"junction");else copyFileSync(member,to,constants.COPYFILE_FICLONE);
  }
 });
 return at;
}

const copyV1=(from:string,to:string):boolean=>{try{if(!existsSync(to)){mkdirSync(dirname(to),{recursive:true});copyFileSync(from,to,constants.COPYFILE_FICLONE);}return true;}catch{return false;}};
const textV1=(file:string):string|undefined=>{try{return readFileSync(file,"utf8");}catch{return undefined;}};
const parsedV1=<T>(text:string|undefined):T|undefined=>{try{return text===undefined?undefined:JSON.parse(text) as T;}catch{return undefined;}};

/** 🗃️ Writes one consistent state of a database that others write and checkpoint to `to`, from a read-only connection (`VACUUM INTO`), never a copy of its files. `false`, with nothing left at `to`, when no such state can be had. Opening a database in write-ahead mode may leave an empty log and a shared memory file beside it; its content stays. */
export function landCopyDatabaseV1(from:string,to:string):boolean{
 let database:SqliteDatabaseV1|undefined;
 try{database=openSqliteSharedV1(from,{readonly:true});retrySqliteBusyV1(()=>database!.run("VACUUM INTO ?",to));return true;}
 catch{rmSync(to,{force:true});return false;}
 finally{database?.close();}
}

/** 🧰️ Gives a job's copy a tool store of its own, seeded from the machine's: one consistent state of the group database, the content files, and of every entry the pointer text read once with the files it names, cloned copy-on-write where the file system can; an entry with a missing file is left out, and without a consistent database no entry is seeded, so the stored start reports not verified. Whatever the copy runs then publishes, collects, pins and sets aside in its own store. The real store is only read; a copy the real store itself lies in is refused before anything changes. A path written out in full still reaches it.
 * @see ./🧪️tests/🐍️.py */
export async function landPrivateToolStoreV1(root:string,overlay:string,signal?:AbortSignal,policy:SealedPolicyV1=sealedPolicyV1):Promise<void>{
 const parts=policy.cacheDirectory.split("/"),real=join(resolve(root),...parts);
 if((existsSync(real)?realpathSync(real):join(realpathSync(root),...parts)).startsWith(realpathSync(overlay)+sep))throw Error("private-tool-store: the copy holds the real store");
 const own=ownWayV1(resolve(root),resolve(overlay),parts);
 writeFileSync(join(own,sealedSeedFileV1),JSON.stringify({version:1,source:resolve(root)}));
 if(!existsSync(real))return;
 if(existsSync(join(real,"contents")))await landCloneTreeV1(join(real,"contents"),join(own,"contents"),signal);
 const database=join(real,"partition.sqlite");
 if(existsSync(database)&&!landCopyDatabaseV1(database,join(own,"partition.sqlite")))return;
 const seeded=(name:string,digest:string):boolean=>{
  if(![digest+".json",digest+".seal.json"].every(file=>copyV1(join(real,name,file),join(own,name,file))))return false;
  const loader=parsedV1<{loader?:string}>(textV1(join(own,name,digest+".seal.json")))?.loader;
  return loader!==undefined&&copyV1(join(real,name,loader+".loader.js"),join(own,name,loader+".loader.js"));
 };
 const entries=new Map<string,string>();
 for(const name of readdirSync(real)){
  const text=textV1(join(real,name,"current.json")),pointer=parsedV1<{entry:string;digest:string}>(text);
  if(pointer===undefined)continue;
  entries.set(pointer.entry,name);
  if(seeded(name,pointer.digest))writeFileSync(join(own,name,"current.json"),text!);
 }
 for(const group of partitionStoredV1(resolve(overlay),policy))for(const pointer of group.pointers){const name=entries.get(pointer.entry);if(name!==undefined)seeded(name,pointer.digest);}
}
''')

W=L+'👷️remote-worker/🟦️.ts'
edit(W,
('import {landBuildOverlayV1,landOverlayRootV1} from "../🪟️overlay/🟦️.ts";\n','import {landBuildOverlayV1,landOverlayRootV1} from "../🪟️overlay/🟦️.ts";\nimport {landPrivateToolStoreV1} from "../🪟️overlay/🧰️tool-store/🟦️.ts";\n'),
('   await landBuildOverlayV1(root,directory,changeset,{},limits);\n','   await landBuildOverlayV1(root,directory,changeset,{},limits);\n   await landPrivateToolStoreV1(root,directory);\n'))

case={"cacheWay":[".🧬semio","🦑️repo","⚡️cache","implementation"],"beside":[".🧬semio/note",".🧬semio/🦑️repo/config",".🧬semio/🦑️repo/⚡️cache/tools/tool"],
 "operations":[{"name":"a publication by a trampoline without the locks","reaches":False},{"name":"a collection of the store","reaches":False},{"name":"a failing tool set aside","reaches":False},{"name":"a stored start","reaches":False}]}
new(M+'🧪️tests/🔣️.json',dumps(case))
new(M+'🧪️tests/🐍️.py','''"""🧰️ Independent Python oracle of `🔣️.json`: makes the way to a linked store real in a copy, seeds it, writes and removes there, and says whether the live tree changed. Usage: python3 -I 🐍️.py"""
import json,os,shutil,sys,tempfile
F=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🔣️.json"),encoding="utf8"))
def link(target,path):
    if sys.platform=="win32":
        import _winapi;_winapi.CreateJunction(target,path)
    else: os.symlink(target,path)
def tree(base):
    return {os.path.relpath(os.path.join(d,f),base):open(os.path.join(d,f),"rb").read() for d,_,fs in os.walk(base) for f in fs}
with tempfile.TemporaryDirectory() as temporary:
    live,copy=os.path.join(temporary,"live"),os.path.join(temporary,"copy");parts=F["cacheWay"];os.makedirs(os.path.join(live,*parts))
    for path in F["beside"]+["/".join(parts)+"/current.json"]:
        full=os.path.join(live,path);os.makedirs(os.path.dirname(full),exist_ok=True);open(full,"w",encoding="utf8").write("live")
    before=tree(live);os.makedirs(copy);link(os.path.join(live,parts[0]),os.path.join(copy,parts[0]))
    at,source,opened=copy,live,False
    for index,part in enumerate(parts):
        at,source=os.path.join(at,part),os.path.join(source,part)
        if os.path.islink(at) or (sys.platform=="win32" and os.path.exists(at) and os.path.realpath(at)!=os.path.abspath(at)):
            os.rmdir(at) if sys.platform=="win32" else os.unlink(at);opened=True
        os.makedirs(at,exist_ok=True)
        if opened and index+1<len(parts):
            for name in os.listdir(source):
                if name==parts[index+1]: continue
                member=os.path.join(os.path.realpath(source),name)
                link(member,os.path.join(at,name)) if os.path.isdir(member) else shutil.copy(member,os.path.join(at,name))
    shutil.copy(os.path.join(source,"current.json"),os.path.join(at,"current.json"))
    open(os.path.join(at,"current.json"),"w",encoding="utf8").write("job");os.remove(os.path.join(at,"current.json"))
    print(json.dumps({"beside":[os.path.exists(os.path.join(copy,path)) for path in F["beside"]],"reaches":tree(live)!=before}))
''')
new(M+'🧪️tests/🟦️.ts','''/** 🧰️ Contract: the copy a worker builds for a job holds a tool store of its own; publishing, collecting, setting aside and running there leave the machine's store as it was.
 * @see ../🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{createHash}from"node:crypto";
import{existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{startImplementationV1}from"../../../../🏛️sealed/🚦️trampoline/🟦️.ts";
import{sealedEntryOfV1,type SealedPolicyV1}from"../../../../🏛️sealed/🟦️.ts";
import{collectSealedStoreV1,resolveSealedImplementationV1}from"../../../../🏛️sealed/📤️promotion/🟦️.ts";
import{withPartitionStoreV1}from"../../../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}from"../../../../🏛️sealed/🧪️tests/🧫️fixtures/🟦️.ts";
import{landPrivateToolStoreV1}from"../🟦️.ts";
import{landWorkerOverlayV1}from"../../../👷️remote-worker/🟦️.ts";
import{readLandPolicyV1,type LandPolicyV1}from"../../../🟦️.ts";
import fixture from"./🔣️.json";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const policy:SealedPolicyV1={...testPolicyV1,promotion:{...testPolicyV1.promotion,spreadMilliseconds:0}};
const snapshot=(directory:string,found:Record<string,string>={},at=""):Record<string,string>=>{
 for(const entry of readdirSync(join(directory,at),{withFileTypes:true})){
  const path=at?`${at}/${entry.name}`:entry.name;
  if(entry.isDirectory())snapshot(directory,found,path);else found[path]=createHash("sha256").update(readFileSync(join(directory,path))).digest("hex");
 }
 return found;
};
const landPolicy=():LandPolicyV1=>{const base=readLandPolicyV1();return{...base,overlay:{...base.overlay,roots:["tool"],rustRoots:[],rootFiles:["*"],inputs:[],links:[".🧬semio"],withheld:[]}} as LandPolicyV1;};

test("the copy a worker builds leaves the real store as it was, whatever the copy does with its own",async()=>{
 const root=realpathSync(makeFixtureWorkspaceV1("A")),base=realpathSync(mkdtempSync(join(tmpdir(),"semio-job-store-")));roots.push(root,base);
 for(const path of fixture.beside){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),"live");}
 await resolveSealedImplementationV1(root,sealedEntryOfV1(root,fixtureEntryV1,policy),{policy,capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,environment:{SEMIO_LANGUAGE:"en"}});
 const real=join(root,...fixture.cacheWay),before=snapshot(real);
 const built=await landWorkerOverlayV1(root,{...process.env,SEMIO_LAND_CACHE:base},landPolicy)({nonce:"0".repeat(32),entries:[],read:async()=>new Uint8Array()});
 try{
  const own=join(built.directory,...fixture.cacheWay),entry=sealedEntryOfV1(built.directory,fixtureEntryV1,policy);
  expect(lstatSync(own).isSymbolicLink()).toBe(false);
  expect(fixture.beside.map(path=>existsSync(join(built.directory,path)))).toEqual(fixture.beside.map(()=>true));
  let published=0;const exit=process.exitCode;
  try{
   process.exitCode=0;
   await startImplementationV1(built.directory,["repo","run","os-hub-ts:two-client-e2e"],{SEMIO_LANGUAGE:"en",SEMIO_REPO_SEAL:"promote",SEMIO_REPO_STORED_ROOT:built.directory},{entry:fixtureEntryV1,policy,promote:async()=>{published++;throw Error("a stored start promotes nothing");}});
   expect(process.exitCode).not.toBe(75);
  }finally{process.exitCode=exit??0;}
  expect(published).toBe(0);
  setFixtureTreeV1(built.directory,"B");
  const publication=await resolveSealedImplementationV1(built.directory,entry,{policy,capture:fixtureCaptureV1(built.directory),loader:fixtureLoaderV1,environment:{SEMIO_LANGUAGE:"en"}});
  collectSealedStoreV1(built.directory,entry,publication.pointer,Date.now()+10*86_400_000,policy);
  withPartitionStoreV1(built.directory,policy,database=>{database.run("INSERT INTO quarantined(digest,at) VALUES(?,?)",publication.pointer.digest,0);});
  expect(snapshot(real)).toEqual(before);
 }finally{built.dispose();}
 expect(snapshot(real)).toEqual(before);
 expect(fixture.beside.map(path=>readFileSync(join(root,path),"utf8"))).toEqual(fixture.beside.map(()=>"live"));
},120_000);

test("the Python oracle finds the same: the neighbours stay reachable and nothing below the live tree changes",()=>{
 const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dirname,"🐍️.py")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual({beside:fixture.beside.map(()=>true),reaches:fixture.operations.some(row=>row.reaches)});
});

test("a copy the real store lies in is refused and nothing in it changes",async()=>{
 const outer=realpathSync(mkdtempSync(join(tmpdir(),"semio-job-store-"))),root=join(outer,"live"),real=join(root,...fixture.cacheWay);roots.push(outer);
 mkdirSync(join(real,"entry"),{recursive:true});writeFileSync(join(real,"entry","current.json"),"live");
 const before=snapshot(outer);
 for(const overlay of [root,outer])await expect(landPrivateToolStoreV1(root,overlay,undefined,policy)).rejects.toThrow("private-tool-store");
 expect(snapshot(outer)).toEqual(before);
});
''')
new(M+'🧪️tests/🗃️consistent/🟦️.ts','''/** 🗃️ Contract: a copy taken while the database is written and checkpointed without a pause is whole, and a pointer whose files are gone is not taken over.
 * @see ../../🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{spawn}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{Database}from"bun:sqlite";
import{sealedPolicyV1}from"../../../../../🏛️sealed/🟦️.ts";
import{landCopyDatabaseV1,landPrivateToolStoreV1}from"../../🟦️.ts";

const roots:string[]=[],scratch=():string=>{const root=realpathSync(mkdtempSync(join(tmpdir(),"semio-consistent-")));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const writer='import{Database}from"bun:sqlite";const db=new Database(process.env.SEMIO_TEST_DATABASE);db.exec("PRAGMA journal_mode=WAL; CREATE TABLE IF NOT EXISTS pair(side TEXT PRIMARY KEY,generation INTEGER,body TEXT)");const put=db.prepare("INSERT OR REPLACE INTO pair VALUES(?,?,?)");for(let n=1;;n++){db.transaction(()=>{put.run("left",n,"x".repeat(20000+n%7));put.run("right",n,"y".repeat(20000));})();if(n%5===0)db.exec("PRAGMA wal_checkpoint(TRUNCATE)");if(n===10)console.log("ready");}';

test("every copy of a database that is written and checkpointed all the time passes its integrity check and holds whole transactions",async()=>{
 const directory=scratch(),file=join(directory,"partition.sqlite"),child=spawn(process.execPath,["-e",writer],{env:{...process.env,SEMIO_TEST_DATABASE:file},stdio:["ignore","pipe","inherit"]});
 try{
  await new Promise<void>((done,failed)=>{child.stdout!.once("data",()=>done());child.once("exit",code=>failed(Error("writer ended "+code)));});
  const generations=new Set<number>();
  for(let round=0;round<60;round++){
   const to=join(directory,`copy-${round}`);
   if(!landCopyDatabaseV1(file,to)){expect(existsSync(to)).toBe(false);continue;}
   const copy=new Database(to,{readonly:true});
   try{
    expect(copy.query("PRAGMA integrity_check").all()).toEqual([{integrity_check:"ok"}]);
    const rows=copy.query("SELECT generation FROM pair ORDER BY side").all() as {generation:number}[];
    expect(rows.length).toBe(2);expect(rows[0]!.generation).toBe(rows[1]!.generation);generations.add(rows[0]!.generation);
   }finally{copy.close();}
   await new Promise(done=>setTimeout(done,5));
  }
  expect(generations.size,"the writer moved while the copies were taken").toBeGreaterThan(1);
 }finally{child.kill();}
},120_000);

test("a pointer whose snapshot is gone is left out, a database that cannot be read seeds no pointer",async()=>{
 const parts=sealedPolicyV1.cacheDirectory.split("/");
 for(const broken of [false,true]){
  const root=scratch(),copy=scratch(),entry=join(...parts,"0".repeat(16)),put=(path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
  const digest="a".repeat(64),loader="b".repeat(64),gone=join(...parts,"1".repeat(16));
  put(join(entry,"current.json"),JSON.stringify({entry:"whole",digest}));put(join(entry,digest+".json"),"{}");put(join(entry,digest+".seal.json"),JSON.stringify({loader}));put(join(entry,loader+".loader.js"),"");
  put(join(gone,"current.json"),JSON.stringify({entry:"gone",digest}));
  if(broken)put(join(...parts,"partition.sqlite"),"not a database");
  await landPrivateToolStoreV1(root,copy);
  expect(existsSync(join(copy,entry,"current.json"))).toBe(!broken);
  expect(existsSync(join(copy,gone,"current.json"))).toBe(false);
  expect(existsSync(join(copy,...parts,"partition.sqlite"))).toBe(false);
 }
});
''')

# red by behaviour: only what live and the first stage already have
new(M+'🧪️tests/🚫️unlocked-job/🟦️.ts','''/** 🚫️ Contract: a job started as the installed worker starts it, whose copy runs a publisher, a collection or a setting aside without any lock, leaves the machine's tool store byte for byte.
 * @see ../../🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{createHash}from"node:crypto";
import{mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,statSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{pathToFileURL}from"node:url";
import{sealedEntryOfV1}from"../../../../../🏛️sealed/🟦️.ts";
import{resolveSealedImplementationV1}from"../../../../../🏛️sealed/📤️promotion/🟦️.ts";
import{withPartitionStoreV1}from"../../../../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,testPolicyV1}from"../../../../../🏛️sealed/🧪️tests/🧫️fixtures/🟦️.ts";
import{createCheckoutTestsV1}from"../../../../../🌐️remote-execution/🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts";
import{landWorkerOverlayV1}from"../../../../👷️remote-worker/🟦️.ts";
import{readLandPolicyV1,type LandPolicyV1}from"../../../../🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const sha=(value:Uint8Array|string):string=>createHash("sha256").update(value).digest("hex");
const cache=testPolicyV1.cacheDirectory.split("/");
const url=(path:string):string=>pathToFileURL(join(import.meta.dirname,path)).href;
const snapshot=(directory:string,found:Record<string,string>={},at=""):Record<string,string>=>{
 for(const entry of readdirSync(join(directory,at),{withFileTypes:true})){
  const path=at?`${at}/${entry.name}`:entry.name;
  if(entry.isDirectory()){snapshot(directory,found,path);continue;}
  if(entry.name.endsWith("-shm")||entry.name.endsWith("-wal")&&statSync(join(directory,path)).size===0)continue;
  found[path]=sha(readFileSync(join(directory,path)));
 }
 return found;
};
const landPolicy=():LandPolicyV1=>{const base=readLandPolicyV1();return{...base,overlay:{...base.overlay,roots:["tool"],rustRoots:[],rootFiles:["*"],inputs:[],links:[".🧬semio"],withheld:[]}} as LandPolicyV1;};
const unlocked=`import{readFileSync,writeFileSync}from"node:fs";
const[kind,sealed,promotion,retention,fixtures]=process.argv.slice(2);
const{sealedEntryOfV1}=await import(sealed),{fixtureEntryV1,testPolicyV1}=await import(fixtures),entry=sealedEntryOfV1(process.cwd(),fixtureEntryV1,testPolicyV1),pointer=JSON.parse(readFileSync(entry.pointer,"utf8"));
if(kind==="publish"){const digest="b".repeat(64);writeFileSync(entry.snapshot(digest),"{}");writeFileSync(entry.pointer,JSON.stringify({...pointer,digest}));}
if(kind==="collect")(await import(promotion)).collectSealedStoreV1(process.cwd(),entry,pointer,Date.now()+10*86400000,testPolicyV1);
if(kind==="set-aside")(await import(retention)).withPartitionStoreV1(process.cwd(),testPolicyV1,database=>{database.run("INSERT OR REPLACE INTO quarantined(digest,at) VALUES(?,?)","c".repeat(64),0);});
`;

const job=async(kind:"publish"|"collect"|"set-aside"):Promise<void>=>{
 const root=realpathSync(makeFixtureWorkspaceV1("A")),base=realpathSync(mkdtempSync(join(tmpdir(),"semio-unlocked-")));roots.push(root,base);
 writeFileSync(join(root,"tool/unlocked.mjs"),unlocked);
 const entry=sealedEntryOfV1(root,fixtureEntryV1,testPolicyV1),old=entry.snapshot("a".repeat(64));
 await resolveSealedImplementationV1(root,entry,{policy:testPolicyV1,capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,environment:{SEMIO_LANGUAGE:"en"}});
 writeFileSync(old,"{}");utimesSync(old,0,0);
 withPartitionStoreV1(root,testPolicyV1,()=>{});
 const real=join(root,...cache),before=snapshot(real),added=new TextEncoder().encode("added\\n");
 const worker=createCheckoutTestsV1({root,repo:"repo",environment:{...process.env,SEMIO_LAND_CACHE:base},waitMilliseconds:1000,pollMilliseconds:1001,
  replica:{origin:"g1-m06",cut:async()=>({"g1-m01":{segment:2,bytes:50}}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>undefined},
  overlay:landWorkerOverlayV1(root,{...process.env,SEMIO_LAND_CACHE:base},landPolicy),
  argv:(_repo,path)=>[process.execPath,"tool/unlocked.mjs",path.split("/")[1]!,url("../../../../../🏛️sealed/🟦️.ts"),url("../../../../../🏛️sealed/📤️promotion/🟦️.ts"),url("../../../../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts"),url("../../../../../🏛️sealed/🧪️tests/🧫️fixtures/🟦️.ts")]});
 const request={version:1,nonce:sha(kind).slice(0,32),file:"tool/unlocked.mjs",fileSha256:sha(unlocked),cut:{"g1-m01":{segment:2,bytes:40}},language:"en",budgetSeconds:60,overlay:{entries:[{path:"tool/added.txt",op:"write",after:sha(added)}],gate:{kind:"tests",paths:["tool/"+kind]}}};
 const run=await worker.begin(new TextEncoder().encode(JSON.stringify(request)),new AbortController().signal,async()=>added);
 if(run.kind!=="run")throw Error(run.message);
 try{
  const ran=spawnSync(run.argv[0]!,run.argv.slice(1),{cwd:run.cwd,env:run.env,encoding:"utf8"});
  expect(ran.status,ran.stderr).toBe(0);
  expect(snapshot(real)).toEqual(before);
 }finally{run.dispose();}
 expect(snapshot(real)).toEqual(before);
};

test("a publisher without locks in a job leaves the real store",()=>job("publish"),120_000);
test("a collection in a job leaves the real store",()=>job("collect"),120_000);
test("setting a tool aside in a job leaves the real store",()=>job("set-aside"),120_000);
''')

json.dump({"version":1,"id":ID,"lane":"agent","title":"A job's copy has a tool store of its own","after":[HOLDS],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')
