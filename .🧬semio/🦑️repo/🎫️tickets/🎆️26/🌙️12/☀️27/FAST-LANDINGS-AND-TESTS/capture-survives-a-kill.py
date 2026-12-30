"""🏗️ Builds `capture-survives-a-kill-stage` from the live texts: a full capture keeps what it copied and the next one resumes, the wait line says what it counted, the directory clone leaves the event loop. Usage: python3 -I capture-survives-a-kill.py"""
import os as _os;_os.environ['SEMIO_REPO_SELF_REINSTALL']='off'  # a direct call of repo may start its own reinstall on the hub (29 December)
import hashlib,json,os,shutil,sys
LIVE='/Users/ueli/Documents/semio/'
STAGE=os.path.expanduser('~/.local/share/semio/capture-survives-a-kill-stage')
S='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/'
texts,bases={},{}

def load(path):
    if path not in texts:
        data=open(LIVE+S+path,'rb').read();bases[S+path]=hashlib.sha256(data).hexdigest();texts[path]=data.decode()
    return texts[path]
def sub(path,old,new,count=1):
    text=load(path);found=text.count(old)
    if found!=count:sys.exit('%s: %r found %d times, wanted %d'%(path,old[:90],found,count))
    texts[path]=text.replace(old,new)
def add(path,text):
    if os.path.exists(LIVE+S+path):sys.exit(path+' exists on live')
    bases[S+path]=None;texts[path]=text

C='🟦️.ts'
sub(C,'import {snapshotCloneHeartbeatV1} from "./⏱️heartbeat/🟦️.ts";\n','import {snapshotCloneHeartbeatV1} from "./⏱️heartbeat/🟦️.ts";\nimport {snapshotResumeDropV1,snapshotResumeKeepV1,snapshotResumeNoteV1,snapshotResumeTakeV1} from "./🧾️resume/🟦️.ts";\n')
sub(C,''' const established=existsSync(directory)&&packed!==undefined&&packed.size!==0;
 let open=false;
 const beginMutation=()=>{if(!open){writeAtomic(manifestPath,JSON.stringify({version:1,open:true,entries:{}}));open=true;}};
 if(!established){
  ports.signal?.throwIfAborted();beginMutation();
  live=Object.create(null);
  rmSync(directory,{recursive:true,force:true});
''',''' const resume={root,directory,manifest:manifestPath,stem:join(base,request.lane)};
 const kept=profilePhaseV1("snapshot.resume.take",()=>snapshotResumeTakeV1(resume,path=>snapshotRemoveFileV1(directory,path)));
 const established=kept!==undefined||existsSync(directory)&&packed!==undefined&&packed.size!==0;
 let open=kept!==undefined,listed=open;
 live=kept;
 const keep=(entries?:ManifestV1["entries"])=>{snapshotResumeKeepV1(resume,entries);open=listed=true;};
 const beginMutation=()=>{if(!open)keep();};
 const note=(paths:readonly string[],done=false)=>{if(listed)snapshotResumeNoteV1(resume,paths,done?entriesOf():undefined);};
 if(!established){
  ports.signal?.throwIfAborted();writeAtomic(manifestPath,JSON.stringify({version:1,open:true,entries:{}}));open=true;
  live=Object.create(null);
  await removeSnapshotDirectory(directory,{recursive:true,force:true});
''')
sub(C,'path=>live===undefined?packed!.find(path)>=0:Object.hasOwn(live,path));\n let copied=0','path=>live===undefined?packed!.find(path)>=0:Object.hasOwn(live,path));\n if(open&&!listed)keep(entriesOf());\n let copied=0')
sub(C,'''  let mutations=0;
  for(const path of gone){''','''  let mutations=0;
  note(gone);
  for(const path of gone){''')
sub(C,'''    const paths=todo.slice(start,start+snapshotCopyMaximumV1);
''','''    const paths=todo.slice(start,start+snapshotCopyMaximumV1),done:string[]=[];
    note(paths);
''')
sub(C,'''      copied++;
     }
     if(++mutations%128===0)await new Promise<void>(resolve=>setImmediate(resolve));
    }
''','''      copied++;
     }
     if(done.push(path)===128)note(done.splice(0),true);
     if(++mutations%128===0)await new Promise<void>(resolve=>setImmediate(resolve));
    }
    note(done,true);
''')
sub(C,'ports.wait?.({reason:"file-churn",seconds:Math.round((now()-began)/1000),count:todo.length,first:todo[0]});','ports.wait?.({reason:round===1?"round-copied":"file-churn",seconds:Math.round((now()-began)/1000),count:todo.length,first:todo[0]});')
sub(C,' if(open)profilePhaseV1("snapshot.manifest.publish",()=>writeAtomic(manifestPath,JSON.stringify({version:1,open:false,entries:entriesOf()})));\n',''' if(open)profilePhaseV1("snapshot.manifest.publish",()=>writeAtomic(manifestPath,JSON.stringify({version:1,open:false,entries:entriesOf()})));
 if(listed)snapshotResumeDropV1(resume);
''')
sub(C,'as "wait.base-queue"|"wait.base-readers"|"wait.file-churn",wait.reason==="file-churn"?{count:wait.count,seconds:wait.seconds,first:wait.first??"-"}:{count:wait.count,seconds:wait.seconds}));','as "wait.base-queue"|"wait.base-readers"|"wait.file-churn"|"wait.round-copied",wait.first===undefined?{count:wait.count,seconds:wait.seconds}:{count:wait.count,seconds:wait.seconds,first:wait.first}));')

sub(C,''' return snapshotLeaseGuardV1(base,request.lane,limits.storage.lockSuffix,async()=>{
  const comparison=join(base,request.lane+limits.storage.lockSuffix,"comparison");
  try{return await captureLaneV1(request,{...ports,base},limits,comparison);}
  finally{rmSync(comparison,{force:true});}
 });
''',''' const running=resolve(base,request.lane);
 return snapshotLeaseGuardV1(base,request.lane,limits.storage.lockSuffix,async()=>{
  if(capturingV1.has(running))throw Error("snapshot-lane-busy: "+request.lane);
  capturingV1.add(running);
  const comparison=join(base,request.lane+limits.storage.lockSuffix,"comparison");
  try{return await captureLaneV1(request,{...ports,base},limits,comparison);}
  finally{capturingV1.delete(running);rmSync(comparison,{force:true});}
 });
''')
load(C);at=texts[C].index('/** 📸️ Captures the source closure of a checkout')
texts[C]=texts[C][:at]+'''/** 🔂️ The lanes this process captures right now: the lease lets its own process enter again (a command captures the lane it took), so two captures of one lane inside one process are refused here, or they would share one folder and one list. */
const capturingV1=new Set<string>();

'''+texts[C][at:]

A='⏩️advance/🟦️.ts'
sub(A,'  if(state?.updating)snapshotWriteAtomicV1(paths.manifest,JSON.stringify({version:1,open:true,entries:{}}));\n','  if(state?.updating&&!snapshotResumableV1(paths.manifest))snapshotWriteAtomicV1(paths.manifest,JSON.stringify({version:1,open:true,entries:{}}));\n')
load(A);first=texts[A].index('\nimport ')+1
texts[A]=texts[A][:first]+'import {snapshotResumableV1} from "../🧾️resume/🟦️.ts";\n'+texts[A][first:]

K='🪟️copy/🟦️.ts'
sub(K,'import {cp} from "node:fs/promises";\n','import {cp} from "node:fs/promises";\nimport {spawn} from "node:child_process";\n')
sub(K,'type DirectoryCloneV1=(source:string,target:string)=>Promise<boolean>;','type DirectoryCloneV1=(source:string,target:string,signal?:AbortSignal)=>Promise<boolean>;')
start=texts[K].index('/** 🪞️ Clones a whole directory');end=texts[K].index('/** 🪟️ Clones a disjoint Windows snapshot')
texts[K]=texts[K][:start]+'''const CLONE_NOFOLLOW_PROGRAM=`const{dlopen,FFIType,ptr}=require("bun:ffi"),[from,to]=["SEMIO_CLONE_FROM","SEMIO_CLONE_TO"].map(name=>Buffer.from(process.env[name]+"\\\\0"));process.exit(dlopen("/usr/lib/libSystem.B.dylib",{clonefile:{args:[FFIType.ptr,FFIType.ptr,FFIType.u32],returns:FFIType.i32}}).symbols.clonefile(ptr(from),ptr(to),1)===0?0:3);`;
/** 🪞️ Clones a whole directory with the one `clonefile(2)` call of APFS (copy-on-write for the entire tree, atomic: the target exists complete or not at all) in a process of its own, because the call blocks its thread for seconds to minutes: the caller's heartbeat keeps speaking and a cancellation answers at once (the clone process is killed and not waited for). `false` when the platform, the volume or the runtime cannot (the caller then clones entry by entry). Measured on this host under load 50: 13.5 s for 197,867 entries against 316 s for `cp -cR`. */
export async function snapshotCloneDirectoryNativeV1(source:string,target:string,signal?:AbortSignal):Promise<boolean>{
 if(process.platform!=="darwin"||!process.versions.bun)return false;
 signal?.throwIfAborted();
 const child=spawn(process.execPath,["-e",CLONE_NOFOLLOW_PROGRAM],{stdio:"ignore",env:{...process.env,SEMIO_CLONE_FROM:source,SEMIO_CLONE_TO:target}});
 let stop=():void=>{};
 try{
  return await new Promise<boolean>((done,refuse)=>{
   stop=()=>{child.kill("SIGKILL");child.unref();refuse(signal!.reason);};
   signal?.addEventListener("abort",stop,{once:true});
   child.once("error",()=>done(false));child.once("exit",code=>done(code===0));
  });
 }finally{signal?.removeEventListener("abort",stop);}
}
'''+texts[K][end:]
sub(K,'import {chmodSync,constants,lstatSync,mkdirSync,readdirSync} from "node:fs";','import {chmodSync,constants,lstatSync,mkdirSync,readdirSync,renameSync} from "node:fs";')
sub(K,'import {cp} from "node:fs/promises";\nimport {spawn} from "node:child_process";\nimport {dirname,join} from "node:path";\n' if False else 'import {dirname,join} from "node:path";\n','import {basename,dirname,join} from "node:path";\nimport {snapshotCloneScratchV1,snapshotCloneSweepV1} from "./🧩️scratch/🟦️.ts";\n')
sub(K,'import {cp} from "node:fs/promises";\n','import {cp,rm} from "node:fs/promises";\n')
sub(K,''' if(platform==="darwin"&&root.isDirectory()&&!root.isSymbolicLink()&&lstatSync(target,{throwIfNoEntry:false})===undefined){
  mkdirSync(dirname(target),{recursive:true});
  const cloned=await profilePhaseV1("snapshot.lane.clone.directory",()=>(ports.directoryClone??snapshotCloneDirectoryNativeV1)(source,target));
  signal?.throwIfAborted();
  if(cloned)return;
 }
''',''' if(platform!=="win32"&&lstatSync(target,{throwIfNoEntry:false})===undefined){
  mkdirSync(dirname(target),{recursive:true});
  await snapshotCloneSweepV1(dirname(target),basename(target));
  const own=snapshotCloneScratchV1(target);
  try{
   const whole=platform==="darwin"&&root.isDirectory()&&!root.isSymbolicLink()&&await profilePhaseV1("snapshot.lane.clone.directory",()=>(ports.directoryClone??snapshotCloneDirectoryNativeV1)(source,own,signal));
   if(!whole)await profilePhaseV1("snapshot.lane.clone.entries",()=>landCloneTreeV1(source,own,signal,ports.platform));
   signal?.throwIfAborted();
   renameSync(own,target);
  }catch(error){if(!signal?.aborted)await rm(own,{recursive:true,force:true});throw error;}
  return;
 }
''')

add('🪟️copy/🧩️scratch/🟦️.ts','''import {randomBytes} from "node:crypto";
import {lstatSync,readdirSync} from "node:fs";
import {rm} from "node:fs/promises";
import {basename,dirname,join} from "node:path";

const SCRATCH=/^\\.(.+)\\.cloning-([1-9][0-9]*)-[0-9a-f]{8}$/u;
const running=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};

/** 🧩️ The name a clone grows under until the process that asked for it publishes it: beside the target, hidden so no lane or donor list takes it for a lane, with that process and a random part. A clone that outlives its owner can only ever appear here. */
export const snapshotCloneScratchV1=(target:string):string=>join(dirname(target),"."+basename(target)+".cloning-"+process.pid+"-"+randomBytes(4).toString("hex"));

/** 🍂️ The clone folders in `folder` (of one lane when named) whose owner is gone; only real directories of exactly this pattern, never a link. */
export function snapshotCloneLeftoversV1(folder:string,lane?:string,alive:(pid:number)=>boolean=running):string[]{
 let names:string[];try{names=readdirSync(folder);}catch{return [];}
 return names.filter(name=>{
  const found=SCRATCH.exec(name);
  return found!==null&&(lane===undefined||found[1]===lane)&&!alive(Number(found[2]))&&lstatSync(join(folder,name),{throwIfNoEntry:false})?.isDirectory()===true;
 }).map(name=>join(folder,name));
}

/** 🧹️ Removes the leftovers of one lane before it is cloned again. */
export async function snapshotCloneSweepV1(folder:string,lane:string):Promise<void>{
 for(const path of snapshotCloneLeftoversV1(folder,lane))await rm(path,{recursive:true,force:true});
}
''')

for path in ('🪨️lane-store/🟦️.ts','🧹️lanes/🟦️.ts'):
    sub(path,'"linked.json","imports.json",limits.storage.manifestFile+".pinning"]','"linked.json","imports.json","resume.jsonl","resume.base.json",limits.storage.manifestFile+".pinning"]')
    sub(path,' snapshotLeaseSweepV1(base,nowMs);\n',' for(const leftover of snapshotCloneLeftoversV1(base))snapshotDeleteDetachedV1(leftover);\n snapshotLeaseSweepV1(base,nowMs);\n')
    sub(path,'import policy from "../🔣️.json" with {type:"json"};\n','import policy from "../🔣️.json" with {type:"json"};\nimport {snapshotCloneLeftoversV1} from "../🪟️copy/🧩️scratch/🟦️.ts";\n')

sub('🎚️convergence/🧬️schema/🔣️.json','"enum": ["base-queue", "base-readers", "file-churn"]','"enum": ["base-queue", "base-readers", "file-churn", "round-copied"]')
T='📖️texts/🔣️.json'
sub(T,'    "wait.file-churn": {\n','''    "wait.round-copied": {
      "en": "{count} files copied in the first round (first: {first}; {seconds} s; reason: round-copied). The next round looks at these again and copies only those that changed meanwhile.",
      "de": "{count} Dateien in der ersten Runde kopiert (erste: {first}; {seconds} s; Grund: round-copied). Die nächste Runde sieht diese noch einmal an und kopiert nur die inzwischen geänderten."
    },
    "wait.file-churn": {
''')

add('🧾️resume/🧬️schema/🔣️.json',json.dumps({"$schema":"http://json-schema.org/draft-07/schema#","title":"The list of a capture that can be resumed","definitions":{"Policy":{"description":"The files beside a lane that carry a running capture, and the names of the temporary files a killed copy leaves.","const":{"version":1,"list":".resume.jsonl","base":".resume.base.json","stubBytes":512,"temporaries":[r"^\.copy-[0-9a-f]+-[0-9a-f]+$",r"\.snapshot-[0-9]+-[0-9a-f]{16}$"]}}}},ensure_ascii=False,indent=1)+'\n')

add('🧾️resume/🟦️.ts','''import {randomBytes} from "node:crypto";
import {appendFileSync,constants,copyFileSync,lstatSync,readdirSync,readFileSync,realpathSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const P=schema.definitions.Policy.const,TEMPORARIES=P.temporaries.map(pattern=>new RegExp(pattern,"u"));

/** 🧾️ What a capture records of one file: its identity and, once known, its content hash. */
export type ResumeRowV1=[string,string|null];
/** 🪪️ What a list belongs to: the capture that began it, the checkout it reads and the very lane folder it fills. */
export type ResumeHeaderV1=Readonly<{version:number;token:string;root:string;directory:string}>;
/** 🗺️ One lane's running capture: the checkout, the lane folder, its manifest and the path stem of the two files beside it. */
export type ResumeAtV1=Readonly<{root:string;directory:string;manifest:string;stem:string}>;

const publish=(path:string,text:string):void=>{const temporary=`${path}.${process.pid}.tmp`;writeFileSync(temporary,text);renameSync(temporary,path);};
const identity=(directory:string):string=>{const row=lstatSync(directory,{bigint:true});return row.dev+":"+row.ino;};
const clean=(path:unknown):path is string=>typeof path==="string"&&!path.startsWith("/")&&path.split("/").every(part=>part!==""&&part!=="."&&part!=="..");

function tokenOf(manifest:string):string|undefined{
 try{
  if(statSync(manifest).size>P.stubBytes)return undefined;
  const stub=JSON.parse(readFileSync(manifest,"utf8")) as {open?:unknown;resume?:unknown};
  return stub.open===true&&typeof stub.resume==="string"?stub.resume:undefined;
 }catch{return undefined;}
}

/** 🚩️ Whether a manifest is the open stub of a capture that keeps a list, so no one may replace it by a plain stub. */
export const snapshotResumableV1=(manifest:string):boolean=>tokenOf(manifest)!==undefined;

/** 🧮️ Folds a list over the entries the lane held when it began: `[path]` says the file is about to change (or go), `[path,identity,hash]` that the lane now holds it. Nothing for a list that is torn, foreign or holds any other row, so it is never trusted in part.
 * @see ./🧪️tests/🔣️.json the language-agnostic vectors */
export function snapshotResumeFoldV1(text:string,header:ResumeHeaderV1,base:Readonly<Record<string,ResumeRowV1>>):Readonly<{entries:Record<string,ResumeRowV1>;unfinished:string[]}>|undefined{
 if(!text.endsWith("\\n"))return undefined;
 const [first,...lines]=text.slice(0,-1).split("\\n"),entries:Record<string,ResumeRowV1>=Object.assign(Object.create(null),base),unfinished=new Set<string>();
 try{
  const found=JSON.parse(first!) as ResumeHeaderV1;
  if(found.version!==header.version||found.token!==header.token||found.root!==header.root||found.directory!==header.directory)return undefined;
  for(const line of lines){
   const row=JSON.parse(line) as unknown;
   if(!Array.isArray(row)||!clean(row[0]))return undefined;
   const [path,print,hash]=row as [string,unknown,unknown];
   if(row.length===1){delete entries[path];unfinished.add(path);}
   else if(row.length===3&&typeof print==="string"&&(hash===null||typeof hash==="string")){entries[path]=[print,hash];unfinished.delete(path);}
   else return undefined;
  }
 }catch{return undefined;}
 return {entries,unfinished:[...unfinished]};
}

/** 📌️ Begins a list before the lane changes: the entries it holds now (given, or the closed manifest cloned), the header, then the open manifest stub that names the list. A kill at any point leaves either the old manifest or a stub whose list is complete so far. */
export function snapshotResumeKeepV1(at:ResumeAtV1,entries?:Readonly<Record<string,ResumeRowV1>>):void{
 const token=randomBytes(8).toString("hex"),base=at.stem+P.base;
 rmSync(at.stem+P.list,{force:true});
 if(entries===undefined){const temporary=`${base}.${process.pid}.tmp`;copyFileSync(at.manifest,temporary,constants.COPYFILE_FICLONE);renameSync(temporary,base);}
 else publish(base,JSON.stringify({version:1,open:false,entries}));
 publish(at.stem+P.list,JSON.stringify({version:P.version,token,root:at.root,directory:identity(at.directory)} satisfies ResumeHeaderV1)+"\\n");
 publish(at.manifest,JSON.stringify({version:1,open:true,entries:{},resume:token}));
}

/** ✍️ Appends one write: the paths about to change, or (with `entries`) what the lane now holds for each. */
export function snapshotResumeNoteV1(at:ResumeAtV1,paths:readonly string[],entries?:Readonly<Record<string,ResumeRowV1>>):void{
 if(paths.length===0)return;
 appendFileSync(at.stem+P.list,paths.map(path=>JSON.stringify(entries?.[path]===undefined?[path]:[path,...entries[path]!])).join("\\n")+"\\n");
}

/** 🛟️ The entries of a lane whose capture was killed, or nothing (then the lane is captured anew). Files that were about to change and the temporary files of the killed copy are removed, never through a linked folder. */
export function snapshotResumeTakeV1(at:ResumeAtV1,remove:(path:string)=>void):Record<string,ResumeRowV1>|undefined{
 const token=tokenOf(at.manifest);
 if(token===undefined)return undefined;
 let folded:ReturnType<typeof snapshotResumeFoldV1>,real:string;
 try{
  const base=JSON.parse(readFileSync(at.stem+P.base,"utf8")) as {version?:unknown;open?:unknown;entries?:Record<string,ResumeRowV1>};
  if(base.version!==1||base.open!==false||base.entries===null||typeof base.entries!=="object")return undefined;
  folded=snapshotResumeFoldV1(readFileSync(at.stem+P.list,"utf8"),{version:P.version,token,root:at.root,directory:identity(at.directory)},base.entries);
  real=realpathSync(at.directory);
 }catch{return undefined;}
 if(folded===undefined)return undefined;
 const swept=new Set<string>(),inside=(folder:string):boolean=>{try{return realpathSync(join(at.directory,folder))===join(real,folder);}catch{return false;}};
 for(const path of folded.unfinished){
  const folder=dirname(path);
  if(!inside(folder))continue;
  try{remove(path);}catch{}
  if(swept.has(folder)||!inside(folder))continue;
  swept.add(folder);
  for(const name of readdirSync(join(at.directory,folder)))if(TEMPORARIES.some(pattern=>pattern.test(name)))rmSync(join(at.directory,folder,name),{force:true});
 }
 return folded.entries;
}

/** 🧹️ Forgets the list once the closed manifest is published. */
export function snapshotResumeDropV1(at:ResumeAtV1):void{rmSync(at.stem+P.list,{force:true});rmSync(at.stem+P.base,{force:true});}
''')

header={"version":1,"token":"0011223344556677","root":"/r","directory":"1:2"}
head=json.dumps(header,separators=(',',':'))+'\n'
base={"a":["p1",None],"b":["p2","h2"]}
rows=lambda *values:''.join(json.dumps(v,separators=(',',':'))+'\n' for v in values)
cases=[
 {"id":"header only keeps the base","text":head,"entries":base,"unfinished":[]},
 {"id":"copied and recorded","text":head+rows(["a"],["c"],["a","p3",None],["c","p4","h4"]),"entries":{"a":["p3",None],"b":["p2","h2"],"c":["p4","h4"]},"unfinished":[]},
 {"id":"about to change when killed","text":head+rows(["a"],["c"],["a","p3",None]),"entries":{"a":["p3",None],"b":["p2","h2"]},"unfinished":["c"]},
 {"id":"removed","text":head+rows(["b"]),"entries":{"a":["p1",None]},"unfinished":["b"]},
 {"id":"torn last line","text":head+'["a","p3",null]',"entries":None},
 {"id":"torn row","text":head+'["a\n',"entries":None},
 {"id":"empty","text":"","entries":None},
 {"id":"another capture","text":head.replace('0011','9911')+rows(["a"]),"entries":None},
 {"id":"another checkout","text":head.replace('"/r"','"/s"'),"entries":None},
 {"id":"another lane folder","text":head.replace('1:2','1:3'),"entries":None},
 {"id":"a row of another shape","text":head+rows(["a","p3"]),"entries":None},
 {"id":"a path that leaves the lane","text":head+rows(["../a"]),"entries":None}]
add('🧾️resume/🧪️tests/🔣️.json',json.dumps({"header":header,"base":base,"cases":cases,"files":600,"killAt":300,"recordedEvery":128},ensure_ascii=False,indent=1)+'\n')

add('🧾️resume/🧪️tests/🐍️.py','''"""🔮️ Folds the resume lists of the vectors on its own, as the oracle of the TypeScript fold."""
import json,sys

def clean(path):
    return isinstance(path,str) and not path.startswith('/') and all(part not in ('','.','..') for part in path.split('/'))

def fold(text,header,base):
    if not text.endswith('\\n'):return None
    lines=text[:-1].split('\\n');entries=dict(base);unfinished=[]
    try:
        if json.loads(lines[0])!=header:return None
        for line in lines[1:]:
            row=json.loads(line)
            if not isinstance(row,list) or not row or not clean(row[0]):return None
            if row[0] in unfinished:unfinished.remove(row[0])
            if len(row)==1:entries.pop(row[0],None);unfinished.append(row[0])
            elif len(row)==3 and isinstance(row[1],str) and (row[2] is None or isinstance(row[2],str)):entries[row[0]]=row[1:]
            else:return None
    except ValueError:return None
    return {'entries':entries,'unfinished':sorted(unfinished)}

vectors=json.load(open(sys.argv[1],encoding='utf8'))
print(json.dumps([fold(case['text'],vectors['header'],vectors['base']) for case in vectors['cases']]))
''')

add('🧾️resume/🧪️tests/💀️killed.ts','''import {writeFileSync} from "node:fs";
import {snapshotCaptureV1} from "../../🟦️.ts";
import {snapshotCloneTreeV1} from "../../🪟️copy/🟦️.ts";

const [root,base,lane,killAt,note]=process.argv.slice(2) as [string,string,string,string,string|undefined];
const die=():void=>{process.kill(process.pid,"SIGKILL");};
let copies=0;
await snapshotCaptureV1({root,lane},{base,heavyMembers:[],link:async()=>{},sleep:async()=>{},afterCopy:()=>{if(++copies===Number(killAt))die();},
 ...note===undefined?{}:{clone:(source:string,target:string,signal?:AbortSignal)=>snapshotCloneTreeV1(source,target,signal,{platform:"darwin",directoryClone:async(_from,own)=>{writeFileSync(note,own);die();return true;}})}});
''')

add('🧾️resume/🧪️tests/🙋️second.ts','''import {snapshotCaptureV1} from "../../🟦️.ts";

const [root,base,lane]=process.argv.slice(2) as [string,string,string];
try{await snapshotCaptureV1({root,lane},{base,heavyMembers:[],link:async()=>{},sleep:async()=>{}});process.stdout.write("captured");}
catch(error){process.stdout.write((error as Error).message);}
''')

add('🧾️resume/🧪️tests/🟦️.ts','''import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {appendFileSync,cpSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative} from "node:path";
import {fileURLToPath} from "node:url";
import vectors from "./🔣️.json" with {type:"json"};
import texts from "../../📖️texts/🔣️.json" with {type:"json"};
import {snapshotCaptureV1} from "../../🟦️.ts";
import {snapshotCloneDirectoryNativeV1,snapshotCloneTreeV1} from "../../🪟️copy/🟦️.ts";
import {snapshotCloneLeftoversV1} from "../../🪟️copy/🧩️scratch/🟦️.ts";
import {snapshotResumableV1,snapshotResumeFoldV1,type ResumeRowV1} from "../🟦️.ts";

const scratch=(run:(directory:string)=>Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-resume-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(root:string,file:string,text:string)=>{mkdirSync(dirname(join(root,file)),{recursive:true});writeFileSync(join(root,file),text);};
const name=(index:number)=>`🧰️framework/a/${String(index).padStart(4,"0")}.ts`;
const live=(directory:string)=>{const root=join(directory,"live");for(let index=0;index<vectors.files;index++)write(root,name(index),`export const v${index}=${index};\\n`);return root;};
const ports=(base:string,extra:Record<string,unknown>={})=>({base,heavyMembers:[],link:async()=>{},sleep:async()=>{},...extra});
const tree=(root:string):Record<string,string>=>Object.fromEntries((readdirSync(root,{recursive:true,withFileTypes:true})).filter(entry=>entry.isFile()).map(entry=>{const path=join(entry.parentPath,entry.name);return[relative(root,path),readFileSync(path,"base64")];}));
const killed=(root:string,base:string,lane:string)=>{const result=spawnSync(process.execPath,[fileURLToPath(new URL("./💀️killed.ts",import.meta.url)),root,base,lane,String(vectors.killAt)],{encoding:"utf8"});expect(result.signal,result.stderr).toBe("SIGKILL");};
const recorded=Math.floor((vectors.killAt-1)/vectors.recordedEvery)*vectors.recordedEvery;

test("the fold of a list matches the vectors",()=>{
 for(const row of vectors.cases){
  const found=snapshotResumeFoldV1(row.text,vectors.header,vectors.base as unknown as Record<string,ResumeRowV1>);
  expect(found===undefined?null:{...found.entries},row.id).toEqual(row.entries as never);
  if(found)expect([...found.unfinished].sort(),row.id).toEqual(row.unfinished!);
 }
});

test("an independent fold agrees with the vectors",()=>{
 const result=Bun.spawnSync(["repo","tools","exec","--light","python","--",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))]);
 expect(result.exitCode,result.stderr.toString()).toBe(0);
 expect(JSON.parse(result.stdout.toString())).toEqual(vectors.cases.map(row=>row.entries===null?null:{entries:row.entries,unfinished:row.unfinished}));
});

test("a capture killed at half is resumed: only the rest is copied and the lane equals one captured in one go",scratch(async directory=>{
 const root=live(directory),base=join(directory,"base"),whole=await snapshotCaptureV1({root,lane:"a"},ports(join(directory,"whole")));
 killed(root,base,"a");
 expect(snapshotResumableV1(join(base,"a.manifest.json"))).toBe(true);
 const resumed=await snapshotCaptureV1({root,lane:"a"},ports(base));
 expect(resumed.copied).toBe(vectors.files-recorded);
 expect(resumed.consistent).toBe(true);
 expect(resumed.digest).toBe(whole.digest);
 expect(tree(resumed.snapshotRoot)).toEqual(tree(whole.snapshotRoot));
 expect(readdirSync(base).filter(entry=>entry.includes(".resume"))).toEqual([]);
}),120000);

test("files that changed or went after the kill are copied anew or removed",scratch(async directory=>{
 const root=live(directory),base=join(directory,"base");
 killed(root,base,"a");
 for(let index=0;index<vectors.files;index+=50)write(root,name(index),`export const changed${index}=true;\\n`);
 rmSync(join(root,name(1)));
 const resumed=await snapshotCaptureV1({root,lane:"a"},ports(base)),whole=await snapshotCaptureV1({root,lane:"a"},ports(join(directory,"whole")));
 expect(resumed.digest).toBe(whole.digest);
 expect(tree(resumed.snapshotRoot)).toEqual(tree(whole.snapshotRoot));
 expect(existsSync(join(resumed.snapshotRoot,name(1)))).toBe(false);
}),120000);

test("a torn or foreign list is never trusted: everything is captured anew",scratch(async directory=>{
 const root=live(directory);
 for(const [lane,spoil] of [["torn",(file:string)=>appendFileSync(file,'["x')],["foreign",(file:string)=>writeFileSync(file,readFileSync(file,"utf8").replace('"token":"','"token":"0'))]] as const){
  const base=join(directory,lane);
  killed(root,base,lane);
  spoil(join(base,lane+".resume.jsonl"));
  expect((await snapshotCaptureV1({root,lane},ports(base))).copied,lane).toBe(vectors.files);
 }
}),120000);

test("a second capture of the same lane, of this process or another, is refused while the first runs and another lane keeps its own list",scratch(async directory=>{
 const root=live(directory),base=join(directory,"base");
 let second:Promise<void>|undefined;
 const first=await snapshotCaptureV1({root,lane:"a"},ports(base,{sleep:async()=>{await(second??=(async()=>{
  await expect(snapshotCaptureV1({root,lane:"a"},ports(base))).rejects.toThrow(/busy/u);
  const other=spawnSync(process.execPath,[fileURLToPath(new URL("./🙋️second.ts",import.meta.url)),root,base,"a"],{encoding:"utf8"});
  expect(other.stdout,other.stderr).toContain("snapshot-lane-busy");
  expect((await snapshotCaptureV1({root,lane:"b"},ports(base))).copied).toBe(vectors.files);
  expect(existsSync(join(base,"a.resume.jsonl"))).toBe(true);
 })());}}));
 expect(second).toBeDefined();
 expect(first.copied).toBe(vectors.files);
}),120000);

test("the first round is reported as files copied, only a later round as churn, in both languages",scratch(async directory=>{
 const root=live(directory),reasons:string[]=[];
 let counter=0;
 await snapshotCaptureV1({root,lane:"a"},ports(join(directory,"base"),{afterCopy:(path:string)=>{if(path===name(0)&&counter<4)write(root,path,`export const moved=${++counter};\\n`);},wait:(wait:{reason:string})=>{reasons.push(wait.reason);}}));
 expect(reasons[0]).toBe("round-copied");
 expect(reasons.slice(1).every(reason=>reason==="file-churn")).toBe(true);
 for(const language of ["en","de"] as const)expect(texts.messages["wait.round-copied"][language]).toContain("round-copied");
}),120000);

const leftovers=(base:string)=>readdirSync(base).filter(entry=>entry.includes(".cloning-"));
async function donated(directory:string){
 const root=live(directory),base=join(directory,"base"),whole=await snapshotCaptureV1({root,lane:"a"},ports(join(directory,"whole")));
 await snapshotCaptureV1({root,lane:"donor"},ports(base));
 return {root,base,whole};
}

test("a clone that finishes after its parent was killed cannot reach the lane the next capture built",scratch(async directory=>{
 const{root,base,whole}=await donated(directory),note=join(directory,"own");
 const result=spawnSync(process.execPath,[fileURLToPath(new URL("./💀️killed.ts",import.meta.url)),root,base,"a","0",note],{encoding:"utf8"});
 expect(result.signal,result.stderr).toBe("SIGKILL");
 const next=await snapshotCaptureV1({root,lane:"a"},ports(base)),late=readFileSync(note,"utf8");
 cpSync(join(base,"donor"),late,{recursive:true});
 writeFileSync(join(late,"foreign.ts"),"late");
 expect(next.digest).toBe(whole.digest);
 expect(tree(next.snapshotRoot)).toEqual(tree(whole.snapshotRoot));
 expect(leftovers(base)).toHaveLength(1);
 expect(snapshotCloneLeftoversV1(base,"a")).toEqual([late]);
}),120000);

test("a clone that finishes after its cancellation cannot reach the lane the next capture built",scratch(async directory=>{
 const{root,base,whole}=await donated(directory),control=new AbortController(),reason=Error("cancel during the clone");
 let late="";
 await expect(snapshotCaptureV1({root,lane:"a"},ports(base,{signal:control.signal,clone:(source:string,target:string,signal?:AbortSignal)=>snapshotCloneTreeV1(source,target,signal,{platform:"darwin",directoryClone:async(_from,own)=>{late=own;control.abort(reason);throw reason;}})}))).rejects.toBe(reason);
 const next=await snapshotCaptureV1({root,lane:"a"},ports(base));
 cpSync(join(base,"donor"),late,{recursive:true});
 writeFileSync(join(late,"foreign.ts"),"late");
 expect(next.digest).toBe(whole.digest);
 expect(tree(next.snapshotRoot)).toEqual(tree(whole.snapshotRoot));
 expect(leftovers(base)).toHaveLength(1);
 expect(snapshotCloneLeftoversV1(base),"its process still runs").toEqual([]);
}),120000);

test("the next clone of a lane removes what dead processes left of it, and nothing else",scratch(async directory=>{
 const source=join(directory,"source"),base=join(directory,"base"),outside=join(directory,"outside"),dead=spawnSync(process.execPath,["-e",""]).pid;
 write(source,"a.ts","a");write(outside,"held.ts","held");
 const gone=".a.cloning-"+dead+"-00000000",kept=[".a.cloning-"+process.pid+"-00000000",".b.cloning-"+dead+"-00000000",".a.cloning-"+dead+"-zz"];
 for(const entry of [gone,...kept])write(base,entry+"/x.ts","x");
 symlinkSync(outside,join(base,".a.cloning-"+dead+"-11111111"),"junction");
 await snapshotCloneTreeV1(source,join(base,"a"),undefined,{platform:process.platform==="darwin"?"darwin":"linux"});
 expect(leftovers(base).sort()).toEqual([...kept,".a.cloning-"+dead+"-11111111"].sort());
 expect(readFileSync(join(outside,"held.ts"),"utf8")).toBe("held");
 expect(readFileSync(join(base,"a","a.ts"),"utf8")).toBe("a");
 expect(snapshotCloneLeftoversV1(base)).toEqual([join(base,kept[1]!)]);
}),120000);

test.skipIf(process.platform!=="darwin")("a directory clone leaves the event loop running and a cancellation answers at once",scratch(async directory=>{
 const root=join(directory,"many");
 for(let index=0;index<6000;index++)write(root,`${index%60}/${index}.ts`,"export const v="+index+";");
 const cloning=snapshotCloneDirectoryNativeV1(root,join(directory,"clone"));
 let ticks=0;const timer=setInterval(()=>{ticks++;},10);
 try{expect(await cloning).toBe(true);}finally{clearInterval(timer);}
 expect(ticks).toBeGreaterThan(0);
 expect(tree(join(directory,"clone"))).toEqual(tree(root));
 const control=new AbortController(),reason=Error("cancelled clone"),pending=snapshotCloneDirectoryNativeV1(root,join(directory,"other"),control.signal);
 control.abort(reason);
 await expect(pending).rejects.toBe(reason);
}),120000);
''')

shutil.rmtree(STAGE,ignore_errors=True)
for path,text in texts.items():
    target=os.path.join(STAGE,'tree',S+path);os.makedirs(os.path.dirname(target),exist_ok=True);open(target,'w').write(text)
os.makedirs(STAGE+'/base',exist_ok=True)
for path,digest in bases.items():
    if digest:shutil.copyfile(LIVE+path,STAGE+'/base/'+digest)
json.dump({"version":1,"id":"capture-survives-a-kill-stage","lane":"agent","title":"A killed capture is resumed, the first round is no churn, the directory clone leaves the event loop","after":[],"bases":bases,"deletes":[]},open(STAGE+'/stage.json','w'),ensure_ascii=False,indent=1)
print(len(texts),'files')
for path in texts:
    full=LIVE+S+path
    if len(full)>256:print('TOO LONG',len(full),path)
