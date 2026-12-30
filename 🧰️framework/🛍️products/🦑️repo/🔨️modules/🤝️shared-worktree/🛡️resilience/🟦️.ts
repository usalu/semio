import {createHash,randomBytes} from "node:crypto";
import {spawn} from "node:child_process";
import {homedir} from "node:os";
import {chmod,lstat,mkdir,open,readdir,readFile,realpath,rename,rm,stat,truncate,writeFile} from "node:fs/promises";
import {dirname,join,relative,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {compileJsonSchemaSubset,type CompiledJsonSchemaSubset} from "../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {eventVersionV1} from "../📒️journal/🟦️.ts";
import {importClosureV1,missingStaticImportsV1,moduleSourcesV1,roleClosureV1,walkSourcesV1,StoreStalledV1,type FailureSummaryV1,type RoleClosureV1,type SealHoleV1} from "./🧱️attestation-support/🟦️.ts";
import type {SidecarStateV1} from "../🔁️replica/🧷️sidecars/🟦️.ts";
import type {TrustV1} from "../🔏️trust/🟦️.ts";
import {PROCESS_IDENTITY_POLICY_V1,processHolderAliveV1,readProcessStartV1,type ProcessStartReaderV1,type ProcessStartReadV1} from "../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";

/** 🧾️ The report of the self-check: whether every module of the replica loaded and every embedded schema and text catalogue is well formed, how many of each were checked, the digest of the checked code (filled in by the command) and the first error. */
export type SelfCheckV1=Readonly<{version:1;ok:boolean;digest:string|null;modules:number;schemas:number;texts:number;error:string|null;skipped?:readonly string[]}>;

/** 🔖️ One sealed copy of the code a daemon proved to start: `files` are the repository-relative paths with their hashes. */
export type SealedCodeV1=Readonly<{version:1;digest:string;createdMs:number;moduleRoot:string;files:readonly Readonly<{path:string;bytes:number;sha256:string;executable:boolean}>[]}>;

/** 📚️ One sealed snapshot on disk, newest first in listings. */
export type CodeSnapshotV1=Readonly<{digest:string;createdMs:number;directory:string}>;

/** 🪧️ A bilingual finding the daemon holds an action back for until the operator decides. */
export type HealthFindingV1=Readonly<{version:1;kind:string;origin:string;reason:string;count:number;sinceMs:number;sample:readonly string[];byte?:number;path?:string;event?:string;segment?:string;lastMs?:number;en:string;de:string}>;

/** 🩹️ What the daemon shows about itself without asking the store: the store state, the refused new code, the recurring failures per kind and the findings that wait for the operator. */
/** 🧭️ The daemon is inside a long turn (first walk, sweep): the heartbeat on its own timer refreshes `wallMs` and says in which `phase` it is and since when, so a reader sees a living daemon that is verifying, not a dead one. */
export type HealthSweepV1=Readonly<{state:"verifying";phase:string;sinceMs:number}>;

export type HealthV1=Readonly<{version:1;wallMs:number;pid:number;code:string;store:"ok"|"stalled"|"unreachable";storeSinceMs:number;pending:Readonly<{code:string;ok:false;reason:string}>|null;failures:readonly FailureSummaryV1[];trust:TrustV1;sidecars?:readonly SidecarStateV1[];findings?:readonly HealthFindingV1[];sweep?:HealthSweepV1}>;

/** 🔤️ The native runtime error codes treated as sharing failures by target mutations. */
export type TargetSharingCodeV1=keyof typeof targetSharingKindsV1;

/** 🧷️ The failed native target mutation. */
export type TargetSharingOperationV1=keyof typeof targetSharingOperationKindsV1;

/** 🪪️ The last sampled target metadata for an EPERM from a staged rename. */
export type RenameEpermTargetV1=keyof typeof renameEpermTargetKindsV1;

/** 🧪️ A pure verdict on a deadline-bounded store state. */
export type StoreStateV1="ok"|"stalled"|"unreachable";

const validators=new Map<string,CompiledJsonSchemaSubset>(),tokenOf=():string=>randomBytes(8).toString("hex");
const bytewise=(left:string,right:string):number=>Buffer.compare(Buffer.from(left),Buffer.from(right));
const posix=(path:string):string=>path.split(sep).join("/");
const gone=(error:unknown):boolean=>(error as {code?:string}).code==="ENOENT";
const sha=(data:Uint8Array|string):string=>createHash("sha256").update(data).digest("hex");

/** 🛡️ Validates a value against one definition of the resilience schema. */
export function requireResilienceShapeV1(definition:"SealedCode"|"CodeLease"|"SelfCheck"|"Health"|"Finding"|"Failure"|"History"|"RefusedPaths"|"Beat"|"BlockedRestart"|"Fallback"|"BootStage"|"Fixture",value:unknown,message:string):void{
 let validator=validators.get(definition);
 if(validator===undefined){validator=compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},schema);validators.set(definition,validator);}
 const errors=validator.validate(value);
 if(errors.length)throw Error(`${message}: ${errors[0]}`);
}

/** 🧰️ The companions of the code: files that no module imports but that provisioning runs from a checkout (the provision scripts, the watchdog scripts they install and the shell and PowerShell entries of the boot program), as `/` paths relative to the module directory, read from `SealCompanionsPolicy` of the resilience schema. A seal carries them next to the imported code (they are part of the seal and its hashes, not of the code digest), so the kit and a machine with an old checkout get them from the same sealed files. */
export const sealCompanionsV1:readonly string[]=Object.freeze([...schema.definitions.SealCompanionsPolicy.const.paths]);

/** 🔑️ The companions that carry the execute bit (`executable` of `SealCompanionsPolicy`). */
export const sealCompanionsExecutableV1:readonly string[]=Object.freeze([...schema.definitions.SealCompanionsPolicy.const.executable]);

/** 🧰️ The companions that exist below `moduleRoot`, sorted, as `/` paths relative to it. */
export async function existingCompanionsV1(moduleRoot:string):Promise<string[]>{
 const found:string[]=[];
 for(const path of sealCompanionsV1)if((await stat(resolve(moduleRoot,...path.split("/"))).catch(()=>undefined))?.isFile()===true)found.push(path);
 return found.sort(bytewise);
}

/** 🕳️ Returns the message of the first problem of a text catalogue (`{languages,messages}` with every message in every language and the same `{name}` placeholders everywhere), or `null`. */
export function textsProblemV1(catalogue:unknown):string|null{
 if(typeof catalogue!=="object"||catalogue===null)return "catalogue must be an object";
 const {languages,messages}=catalogue as {languages?:unknown;messages?:unknown};
 if(!Array.isArray(languages)||languages.length===0||languages.some(item=>typeof item!=="string"||item===""))return "languages must be a non-empty list of names";
 if(new Set(languages).size!==languages.length)return "languages must be unique";
 if(typeof messages!=="object"||messages===null||Array.isArray(messages))return "messages must be an object";
 for(const [key,message] of Object.entries(messages)){
  if(typeof message!=="object"||message===null)return `message ${key} must be an object`;
  const keys=Object.keys(message);
  if(keys.length!==languages.length||languages.some(language=>!keys.includes(language as string)))return `message ${key} must have exactly the languages ${languages.join(",")}`;
  let reference:string|undefined;
  for(const language of languages as string[]){
   const text=(message as Record<string,unknown>)[language];
   if(typeof text!=="string"||text==="")return `message ${key} has no text in ${language}`;
   const names=[...new Set([...text.matchAll(/\{([a-z0-9]+)\}/gu)].map(match=>match[1]!))].sort().join(",");
   if(reference===undefined)reference=names;else if(reference!==names)return `message ${key} differs in its placeholders between the languages`;
  }
 }
 return null;
}

/** 🔬️ Loads every module of the replica, compiles every definition (`definitions` or `$defs`) of every embedded schema and validates every text catalogue below `root`; it opens no store and no worktree state. Never throws: the first problem comes back in `error`. */
export async function selfCheckV1(root:string,signal?:AbortSignal):Promise<SelfCheckV1>{
 let modules=0,schemas=0,texts=0;
 try{
  const main=process.argv[1]===undefined?undefined:await realpath(process.argv[1]).catch(()=>undefined);
  for(const path of await moduleSourcesV1(root)){
   signal?.throwIfAborted();
   if(main!==undefined&&await realpath(join(root,...path.split("/"))).catch(()=>undefined)===main){modules++;continue;}
   try{await import(pathToFileURL(join(root,...path.split("/"))).href);}catch(error){throw Error(`module ${path} does not load: ${error instanceof Error?error.message:String(error)}`);}
   modules++;
  }
  const documents:string[]=[];
  await walkSourcesV1(root,"",documents,name=>name==="🔣️.json");
  for(const path of documents.sort(bytewise)){
   signal?.throwIfAborted();
   const parts=path.split("/"),kind=parts[parts.length-2];
   if(kind!=="🧬️schema"&&kind!=="📖️texts")continue;
   let document:unknown;
   try{document=JSON.parse(await readFile(join(root,...parts),"utf8"));}catch(error){throw Error(`${path} is not valid JSON: ${(error as Error).message}`);}
   if(kind==="📖️texts"){
    const problem=textsProblemV1(document);
    if(problem!==null)throw Error(`${path}: ${problem}`);
    texts++;
   }else{
    const section=(document as {definitions?:unknown}).definitions===undefined?"$defs":"definitions",definitions=(document as Record<string,unknown>)[section];
    if(typeof definitions!=="object"||definitions===null||Array.isArray(definitions))throw Error(`${path}: schema without definitions`);
    for(const name of Object.keys(definitions)){try{compileJsonSchemaSubset({$ref:`#/${section}/${name}`},document as never);}catch(error){throw Error(`${path}: definition ${name} does not compile: ${(error as Error).message}`);}}
    schemas++;
   }
  }
  return {version:1,ok:true,digest:null,modules,schemas,texts,error:null};
 }catch(error){return {version:1,ok:false,digest:null,modules,schemas,texts,error:(error instanceof Error?error.message:String(error)).slice(0,2048)};}
}

/** ✂️ The members of a self-check report that this code knows (the properties of the `SelfCheck` definition): the child is the newer code and may print members that this daemon has never heard of, which must not make an exit-0 check count as failed (the 11/30 `skipped` member refused every code update of the fleet for a day); a value that is not an object stays as it is and fails the closed shape.
 * @see ./🧬️schema/🔣️.json */
export function selfCheckCoreV1(value:unknown):unknown{
 if(typeof value!=="object"||value===null||Array.isArray(value))return value;
 const known=Object.keys((schema.definitions.SelfCheck as {properties:Record<string,unknown>}).properties);
 return Object.fromEntries(Object.entries(value).filter(([name])=>known.includes(name)));
}

/** 🚀️ The outcome of a self-check child process. */
export type SelfCheckRunV1=Readonly<{ok:boolean;reason:string;digest:string|null}>;

/** 🧫️ Runs the self-check in a fresh process: `command` with `args` (the same runtime on the replica script with `self-check`) in `cwd`, killed after `timeoutMs` or when `signal` aborts; success is exit code 0 with a report line that says `ok`. Nothing else is shared with the daemon. */
export function runSelfCheckV1(options:Readonly<{command:string;args:readonly string[];cwd:string;timeoutMs:number;signal?:AbortSignal;environment?:Readonly<Record<string,string|undefined>>}>):Promise<SelfCheckRunV1>{
 return new Promise(done=>{
  let finished=false,out="",err="";
  let child:ReturnType<typeof spawn>;
  const finish=(result:SelfCheckRunV1):void=>{if(finished)return;finished=true;clearTimeout(timer);options.signal?.removeEventListener("abort",abort);done(result);};
  const kill=():void=>{try{child?.kill("SIGKILL");}catch{}};
  const timer=setTimeout(()=>{kill();finish({ok:false,reason:`self-check timed out after ${options.timeoutMs} ms`,digest:null});},options.timeoutMs);
  const abort=():void=>{kill();finish({ok:false,reason:"self-check cancelled",digest:null});};
  if(options.signal?.aborted===true){abort();return;}
  options.signal?.addEventListener("abort",abort,{once:true});
  try{child=spawn(options.command,[...options.args],{cwd:options.cwd,env:{...process.env,...options.environment} as NodeJS.ProcessEnv,stdio:["ignore","pipe","pipe"],windowsHide:true});}
  catch(error){finish({ok:false,reason:`self-check could not start: ${(error as Error).message}`,digest:null});return;}
  child.stdout?.on("data",chunk=>{if(out.length<65536)out+=String(chunk);});
  child.stderr?.on("data",chunk=>{if(err.length<65536)err+=String(chunk);});
  child.on("error",error=>{finish({ok:false,reason:`self-check could not start: ${error.message}`,digest:null});});
  child.on("close",code=>{
   let report:SelfCheckV1|undefined;
   for(const line of out.split("\n").reverse()){
    if(!line.startsWith("{"))continue;
    try{const value=selfCheckCoreV1(JSON.parse(line) as unknown);requireResilienceShapeV1("SelfCheck",value,"Closed self-check report required");report=value as SelfCheckV1;break;}catch{}
   }
   if(code===0&&report?.ok===true){finish({ok:true,reason:"",digest:report.digest});return;}
   const detail=report?.error??err.trim().split("\n").filter(line=>line!=="").pop()??"";
   finish({ok:false,reason:(`self-check ${code===null?"was killed":`exited with ${code}`}${detail===""?"":`: ${detail}`}`).slice(0,512),digest:report?.digest??null});
  });
 });
}

/** 🔑️ The layout of the local sealed code snapshots (`CodeSnapshotLayoutPolicy` of the resilience schema). */
export const CODE_SNAPSHOT_LAYOUT_V1=schema.definitions.CodeSnapshotLayoutPolicy.const;

/** 📁️ The directory below the worktree that holds the sealed code snapshots. */
export function codeDirectoryV1(root:string):string{return join(root,...CODE_SNAPSHOT_LAYOUT_V1.directory);}

/** 🔑️ The name of the local directory of a snapshot: the leading hex characters of its digest. */
export const codeSnapshotKeyV1=(digest:string):string=>digest.slice(0,CODE_SNAPSHOT_LAYOUT_V1.keyCharacters);

/** 📂️ The local directory of the sealed snapshot with `digest`. */
export const codeSnapshotDirectoryV1=(root:string,digest:string):string=>join(codeDirectoryV1(root),codeSnapshotKeyV1(digest));

/** 📚️ Lists the sealed snapshots of a worktree, newest first; a directory without a readable seal is not listed. */
export async function listCodeSnapshotsV1(root:string):Promise<CodeSnapshotV1[]>{
 const base=codeDirectoryV1(root),found:CodeSnapshotV1[]=[];
 for(const name of await readdir(base).catch(()=>[] as string[])){
  if(!new RegExp(`^[0-9a-f]{${CODE_SNAPSHOT_LAYOUT_V1.keyCharacters}}$`,"u").test(name))continue;
  try{
   const seal=JSON.parse(await readFile(join(base,name,"sealed.json"),"utf8")) as unknown;
   requireResilienceShapeV1("SealedCode",seal,"Closed sealed code required");
   if(codeSnapshotKeyV1((seal as SealedCodeV1).digest)===name)found.push({digest:(seal as SealedCodeV1).digest,createdMs:(seal as SealedCodeV1).createdMs,directory:join(base,name)});
  }catch{}
 }
 return found.sort((left,right)=>right.createdMs-left.createdMs||(left.digest<right.digest?-1:1));
}

/** 🪧️ Where the processes that run from a sealed snapshot are noted (`<key>-<pid>.json`), beside the snapshots so that a rebuild of one keeps the notes. */
export const codeUseDirectoryV1=(root:string):string=>join(codeDirectoryV1(root),CODE_SNAPSHOT_LAYOUT_V1.useDirectory);

/** ✍️ Notes that the process `pid`, alive now, runs from the sealed snapshot of `digest`. Its launcher writes this before the process loads a file of it; `markedMs` is the clock while the process lives, so whoever gets the pid later started after it. Schema `CodeUse`. */
export async function claimCodeSnapshotV1(root:string,digest:string,pid:number=process.pid,now:number=Date.now()):Promise<void>{
 const directory=codeUseDirectoryV1(root);
 await mkdir(directory,{recursive:true});
 await writeFile(join(directory,`${codeSnapshotKeyV1(digest)}-${pid}.json`),JSON.stringify({version:1,pid,markedMs:now}));
}

/** ⚖️ Whether a note still holds its snapshot, from what reading its pid found: free only when the process is gone or one that started after the note was written; anything not known holds. */
export function codeUseHoldsV1(markedMs:number|undefined,seen:ProcessStartReadV1,toleranceMs:number=PROCESS_IDENTITY_POLICY_V1.toleranceMilliseconds):boolean{
 if(seen==="gone")return false;
 return seen==="unknown"||markedMs===undefined||seen<=markedMs+toleranceMs;
}

/** 🔒️ Whether a living process runs from the sealed snapshot of `digest`, as far as the notes say; notes that hold nothing any more are removed, and notes that cannot be listed count as use. */
export async function codeSnapshotUsedV1(root:string,digest:string,read:ProcessStartReaderV1=readProcessStartV1):Promise<boolean>{
 const directory=codeUseDirectoryV1(root),key=codeSnapshotKeyV1(digest);
 let names:string[];
 try{names=await readdir(directory);}catch(error){return (error as NodeJS.ErrnoException).code!=="ENOENT";}
 let used=false;
 for(const name of names){
  const pid=name.startsWith(`${key}-`)&&name.endsWith(".json")?Number(name.slice(key.length+1,-5)):Number.NaN;
  if(!Number.isSafeInteger(pid)||pid<1)continue;
  let markedMs:number|undefined;
  try{const found=(JSON.parse(await readFile(join(directory,name),"utf8")) as {markedMs?:unknown}).markedMs;if(typeof found==="number")markedMs=found;}catch{}
  if(codeUseHoldsV1(markedMs,read(pid,process.platform)))used=true;
  else await rm(join(directory,name),{force:true});
 }
 return used;
}

/** ✂️ Keeps the newest `keep` sealed snapshots and every one a living process runs from, and removes the others and every unfinished `.tmp-` directory older than an hour; returns the removed digests. */
export async function pruneCodeSnapshotsV1(root:string,keep:number,now:number=Date.now(),read:ProcessStartReaderV1=readProcessStartV1):Promise<string[]>{
 const removed:string[]=[],base=codeDirectoryV1(root);
 for(const snapshot of (await listCodeSnapshotsV1(root)).slice(Math.max(0,keep))){
  if(await codeSnapshotUsedV1(root,snapshot.digest,read))continue;
  await rm(snapshot.directory,{recursive:true,force:true});removed.push(snapshot.digest);
 }
 for(const name of await readdir(base).catch(()=>[] as string[])){
  if(!name.startsWith(".tmp-"))continue;
  const info=await stat(join(base,name)).catch(()=>undefined);
  if(info!==undefined&&now-info.mtimeMs>3_600_000)await rm(join(base,name),{recursive:true,force:true});
 }
 return removed;
}

/** 🚪️ The sources that start the daemon, relative to the module: the supervisor (its static imports are the boot), the replica command it loads by a computed path, the self-check module and the digest module. A seal whose static imports from them have a hole is refused. */
export const sealEntriesV1:readonly string[]=Object.freeze(["🔁️replica/🛟️supervisor/🟦️.ts","🔁️replica/⌨️command/🟦️.ts","🛡️resilience/🟦️.ts","🩺️attest/🟦️.ts"]);

/** 🛰️ The code the sidecar roles run, as `SealRolesPolicy` of the resilience schema declares it: the launcher, the module directories each role imports and which literal reads count. */
export type SealRolesV1=Readonly<{sidecar:string;module:string;roles:Readonly<Record<string,readonly string[]>>;reads:Readonly<{call:string;extensions:readonly string[]}>}>;

/** 🛰️ The roles of the schema: a seal covers the closure of every one of them and a snapshot is chosen for a role only when its closure is whole. */
export const sealRolesV1:SealRolesV1=schema.definitions.SealRolesPolicy.const;

/** 🚪️ The entries of the sidecar roles, as `/` paths relative to the worktree: the launcher and the `🟦️.ts` of the module directories of `role`, of every role when none is named. */
export function sealRoleEntriesV1(roles:SealRolesV1=sealRolesV1,role?:string):string[]{
 const directory=roles.sidecar.split("/").slice(0,-1).join("/"),names=role===undefined?[...new Set(Object.values(roles.roles).flat())]:[...roles.roles[role]??[]];
 return [roles.sidecar,...names.map(name=>`${directory}/${name}/${roles.module}`)];
}

/** 🕸️ The closure of the sidecar roles in the tree below `root`, `{files:[],holes:[]}` when the tree has no sidecar directory at all (a module checked out alone). */
export async function sealRoleClosureV1(root:string,roles:SealRolesV1=sealRolesV1):Promise<RoleClosureV1>{
 if(!await stat(resolve(root,...roles.sidecar.split("/").slice(0,-1))).then(info=>info.isDirectory(),()=>false))return {files:[],holes:[]};
 return roleClosureV1(root,sealRoleEntriesV1(roles),roles.reads.extensions);
}

/** 🕳️ The holes of a sealed snapshot for the code of one role (`entries`, relative to the worktree): the files its closure needs that `files/` of the snapshot lacks. Empty when the snapshot can run the role. A snapshot sealed before the closure was sealed lacks the files it reads at run time and is refused here.
 * @see ../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🪂️sealed-fallback/🟦️.ts `newestSealedSnapshotV1` */
export async function snapshotRoleHolesV1(directory:string,entries:readonly string[],roles:SealRolesV1=sealRolesV1):Promise<readonly SealHoleV1[]>{
 return (await roleClosureV1(join(directory,"files"),entries,roles.reads.extensions)).holes;
}

/** 📝️ The refusal reason of a hole, the first 256 characters of `incomplete-tree:<file> imports|reads <missing file>`. */
export const sealHoleReasonV1=(hole:SealHoleV1):string=>`incomplete-tree:${hole.path===""?"entry":hole.path} ${hole.kind==="read"?"reads":"imports"} ${hole.target}`.slice(0,256);

/** 🔒️ The inputs of a seal: the worktree root, the module root inside it, the digest the checked code has, how to compute that digest of a copy, the clock, how many snapshots to keep (2), the sidecar roles whose closure is sealed (the schema's) and cancellation. */
export type SealOptionsV1=Readonly<{root:string;moduleRoot:string;digest:string;digestOf:(moduleRoot:string)=>Promise<string>;now?:()=>number;keep?:number;roles?:SealRolesV1;signal?:AbortSignal}>;

/** ⚙️ Whether a file has an execute bit, `false` on a platform without one. */
export const executableBitV1=async(file:string):Promise<boolean>=>process.platform==="win32"?false:((await stat(file)).mode&0o111)!==0;

/** 🧰️ Whether the companions of a seal are the companions on disk now: every companion that exists below `moduleRoot` is in the seal with the same hash, and the seal holds none that is gone; the execute bit of every sealed file is the one on disk (a `chmod` alone changes no digest). A seal written before the companions or the bits existed is not current. */
export async function companionsCurrentV1(root:string,moduleRoot:string,seal:SealedCodeV1):Promise<boolean>{
 const prefix=posix(relative(root,moduleRoot)),listed=new Map(seal.files.map(file=>[file.path,file.sha256])),present=await existingCompanionsV1(moduleRoot);
 if(process.platform!=="win32")for(const file of seal.files)if(await executableBitV1(resolve(root,...file.path.split("/"))).catch(()=>undefined)!==file.executable)return false;
 for(const path of sealCompanionsV1){
  const full=`${prefix}/${path}`,data=present.includes(path)?await readFile(resolve(moduleRoot,...path.split("/"))).catch(()=>undefined):undefined;
  if(data===undefined?listed.has(full):listed.get(full)!==sha(data))return false;
 }
 return true;
}

/** 🔒️ Seals a copy of the code that was just checked (and, for the sidecar roles, the closure of every role: the files they import and the files they read at run time by a literal `new URL("./x.json", …)`; a tree that lacks a file of it is refused as `incomplete-tree:…`) into `.cache/f/k/<first 12 hex of the digest>/`: the module sources and every file they import, mirrored below `files/` at their repository-relative paths, then `sealed.json` with the hashes, written last into a private `.tmp-` directory that is renamed into place, so a snapshot either is complete or does not exist. The digest of the copy must equal `digest` (else the code changed while it was copied and nothing is sealed). An existing seal of the same digest is only refreshed to be the newest, unless it lacks a companion or a file of the role closure: then a new one is built next to it and swapped in by two renames, so that a role that runs from it never finds its snapshot gone while the copy is made. Afterwards only the newest `keep` snapshots stay. */
export async function sealCodeV1(options:SealOptionsV1):Promise<Readonly<{created:boolean;directory:string|null;reason:string|null}>>{
 const {root,moduleRoot,digest,signal}=options,now=options.now??Date.now,base=codeDirectoryV1(root),target=codeSnapshotDirectoryV1(root,digest),moduleRelative=posix(relative(root,moduleRoot));
 if(moduleRelative.startsWith("..")||moduleRelative==="")return {created:false,directory:null,reason:"module-outside-root"};
 let replacing=false;
 const closure=await sealRoleClosureV1(root,options.roles??sealRolesV1);
 if(closure.holes.length>0)return {created:false,directory:null,reason:sealHoleReasonV1(closure.holes[0]!)};
 const existing=await readFile(join(target,"sealed.json"),"utf8").catch(()=>undefined);
 if(existing!==undefined){
  try{
   const seal=JSON.parse(existing) as SealedCodeV1;
   requireResilienceShapeV1("SealedCode",seal,"Closed sealed code required");
   if(!await companionsCurrentV1(root,moduleRoot,seal))throw Error("stale-companions");
   const held=new Set(seal.files.map(file=>file.path));
   if(closure.files.some(path=>!held.has(path)))throw Error("stale-roles");
   const temporary=join(target,`sealed.${tokenOf()}`);
   await writeFile(temporary,JSON.stringify({...seal,createdMs:now()}));await rename(temporary,join(target,"sealed.json"));
   await pruneCodeSnapshotsV1(root,options.keep??2,now());
   return {created:false,directory:target,reason:null};
  }catch{replacing=true;}
 }
 const sources=await moduleSourcesV1(moduleRoot),lacking=await missingStaticImportsV1(moduleRoot,sealEntriesV1.filter(path=>sources.includes(path)));
 if(lacking.length>0)return {created:false,directory:null,reason:`incomplete-tree:${lacking[0]!.path} imports ${lacking[0]!.target}`.slice(0,256)};
 const all=[...new Set([...[...new Set([...sources,...await importClosureV1(moduleRoot,sources),...await existingCompanionsV1(moduleRoot)])].map(path=>resolve(moduleRoot,...path.split("/"))),...closure.files.map(path=>resolve(root,...path.split("/")))])];
 const temporary=join(base,`.tmp-${tokenOf()}`),copied=join(temporary,"files"),files:{path:string;bytes:number;sha256:string;executable:boolean}[]=[];
 try{
  for(const file of all){
   signal?.throwIfAborted();
   const path=posix(relative(root,file));
   if(path.startsWith(".."))throw Error(`outside-root:${path}`);
   const destination=join(copied,...path.split("/")),data=await readFile(file),executable=await executableBitV1(file);
   await mkdir(dirname(destination),{recursive:true});
   await writeFile(destination,data,{mode:executable?0o755:0o644});
   if(executable)await chmod(destination,0o755);
   files.push({path,bytes:data.length,sha256:sha(data),executable});
  }
  if(await options.digestOf(join(copied,...moduleRelative.split("/")))!==digest){await rm(temporary,{recursive:true,force:true});return {created:false,directory:null,reason:"code-changed-while-copying"};}
  const seal:SealedCodeV1={version:1,digest,createdMs:now(),moduleRoot:moduleRelative,files:files.sort((left,right)=>bytewise(left.path,right.path))};
  requireResilienceShapeV1("SealedCode",seal,"Closed sealed code required");
  const handle=await open(join(temporary,"sealed.json"),"w");
  try{await handle.writeFile(JSON.stringify(seal));await handle.sync();}finally{await handle.close();}
  if(replacing){
   const aside=join(base,`.tmp-old-${tokenOf()}`);
   await rename(target,aside).catch(()=>undefined);
   try{await rename(temporary,target);}catch(error){await rename(aside,target).catch(()=>undefined);throw error;}
   await rm(aside,{recursive:true,force:true});
  }else try{await rename(temporary,target);}catch(error){if(!(await stat(join(target,"sealed.json")).then(()=>true,()=>false)))throw error;await rm(temporary,{recursive:true,force:true});}
 }catch(error){
  await rm(temporary,{recursive:true,force:true});
  if(signal?.aborted===true)throw error;
  return {created:false,directory:null,reason:(error instanceof Error?error.message:String(error)).slice(0,256)};
 }
 await pruneCodeSnapshotsV1(root,options.keep??2,now());
 return {created:true,directory:target,reason:null};
}

/** 🔎️ Re-hashes every file of a sealed snapshot against its seal; the first mismatch or missing file comes back as the reason, `null` when the snapshot is intact. */
export async function verifyCodeSnapshotV1(directory:string,progress:CodeStoreProgressV1={}):Promise<string|null>{
 try{
  const seal=JSON.parse(await readFile(join(directory,"sealed.json"),"utf8")) as SealedCodeV1;
  requireResilienceShapeV1("SealedCode",seal,"Closed sealed code required");
  for(const file of seal.files){
   progress.signal?.throwIfAborted();
   const data=await readFile(join(directory,"files",...file.path.split("/"))).catch(()=>undefined);
   progress.beat?.();
   if(data===undefined)return `missing ${file.path}`;
   if(data.length!==file.bytes||sha(data)!==file.sha256)return `changed ${file.path}`;
  }
  return null;
 }catch(error){return error instanceof Error?error.message:String(error);}
}

/** ⏱️ The inputs of the store guard: the reachability probe (a `stat` of the store root), the deadline after which an unanswered store call counts as stalled, the clock and the state-change callback. */
export type StoreGuardOptionsV1=Readonly<{probe:()=>Promise<boolean>;deadlineMs:number;now:()=>number;changed:(state:StoreStateV1)=>void}>;

/** 🛑️ A turn of store work: it finished (`done` with its value), it was abandoned because the store stopped answering (`stalled`), or it was not started because an earlier turn is still outstanding (`busy`). */
export type StoreTurnV1<T>=Readonly<{status:"done";value:T}>|Readonly<{status:"stalled"|"busy"}>;

/** 🚧️ A deadline guard around a store that may hang: a blocked filesystem call cannot be cancelled in Node or Bun (it holds a worker thread until the kernel returns), so the guard never waits for one. `reachable` probes the store with at most one outstanding probe and answers `false` once a probe is older than the deadline; `turn` runs a body of store work with an abort signal and abandons it (aborting the signal, so no new call starts once the blocked one returns) as soon as a probe has been outstanding for the deadline and the work has not called `beat` within the deadline either (an upload that moves bytes, flushes or verifies is alive, whatever a probe on the same saturated mount says; a multi-gigabyte pack was abandoned and restarted from zero in a loop before); `call` runs one store call under the deadline. While the state is not `ok` no turn and no call starts, so at most the already blocked calls plus one probe are outstanding. When a probe answers again and the abandoned work has returned the state is `ok` again without a restart. */
export type StoreGuardV1={state():StoreStateV1;since():number;beat():void;reachable():Promise<boolean>;turn<T>(work:(signal:AbortSignal)=>Promise<T>,outer?:AbortSignal):Promise<StoreTurnV1<T>>;call<T>(work:()=>Promise<T>):Promise<T>;outstanding():number;latchedSince():number|undefined};

const leakedCallsMaximumV1=4,leakedForgetDeadlinesV1=30;

/** ⏱️ The policy of the admission reads: base deadline, growth factor and cap.
 * @see ./🧬️schema/🔣️.json */
export const STORE_DEADLINE_POLICY_V1=schema.definitions.StoreDeadlinePolicy.const;

/** ⏱️ The deadline of the next bounded admission read after `overruns` consecutive overruns: `baseMs * factor^overruns`, at most `maxMs`; a completed operation resets the count, so a mount that answers slower than the base deadline is waited for instead of refused for ever.
 * @see ./🧬️schema/🔣️.json */
export function storeDeadlineV1(overruns:number,policy:typeof STORE_DEADLINE_POLICY_V1=STORE_DEADLINE_POLICY_V1):number{
 return Math.min(policy.maxMs,policy.baseMs*policy.factor**Math.min(overruns,32));
}

/** ⏱️ A bounded store read with a deadline that grows per overrun: `run` fails with `StoreStalledV1` when the work outlasts `deadline(overruns)` and counts the overrun, `reset` ends the streak once a whole operation (an admission, a drift check) completed, so the reads inside one operation share the grown deadline.
 * @see ./🧬️schema/🔣️.json */
export function createBoundedReadV1(options:Readonly<{deadline?:number;usable:(deadlineMs:number)=>Promise<boolean>;policy?:typeof STORE_DEADLINE_POLICY_V1}>):Readonly<{run<T>(work:()=>Promise<T>):Promise<T>;reset():void;overruns():number}>{
 let overruns=0;
 return {
  overruns:()=>overruns,
  reset:()=>{overruns=0;},
  async run<T>(work:()=>Promise<T>):Promise<T>{
   const deadline=options.deadline??storeDeadlineV1(overruns,options.policy);
   if(!await options.usable(deadline))throw new StoreStalledV1();
   let timer:ReturnType<typeof setTimeout>|undefined;
   try{return await Promise.race([work(),new Promise<never>((_,fail)=>{timer=setTimeout(()=>{fail(new StoreStalledV1());},deadline);timer.unref?.();})]);}
   catch(error){if(error instanceof StoreStalledV1)overruns++;throw error;}
   finally{clearTimeout(timer);}
  }
 };
}

/** 🏭️ Creates a store guard. A call or probe that never returns holds a worker thread for ever: it is abandoned and forgotten at once, so it cannot hold the guard (`turn` and `call` are free again as soon as the store answers a probe, five deadlines after the abandonment), but at most four such leaked threads are tolerated, each for thirty deadlines (a thread that is still hung after that is forgotten, so a hard mount that never returns cannot refuse every later call for ever), because the thread pool must keep threads for the calls that work; a probe that has not answered after three deadlines is orphaned the same way and a new one is started, so a store that hangs one call does not stay stalled for ever. */
export function createStoreGuardV1(options:StoreGuardOptionsV1):StoreGuardV1{
 let state:StoreStateV1="ok",since=options.now(),beatMs=options.now(),probing:{promise:Promise<void>;startedAt:number;orphan:boolean}|undefined,turning=false,calling=false,abandoned=0,abandonedAt=0;
 const leaks=new Map<object,number>();
 const leakedCount=():number=>{const horizon=options.now()-leakedForgetDeadlinesV1*options.deadlineMs;for(const [token,at] of leaks)if(at<=horizon)leaks.delete(token);return leaks.size;};
 const set=(next:StoreStateV1):void=>{if(next===state)return;state=next;since=options.now();options.changed(next);};
 const wait=(milliseconds:number):Readonly<{promise:Promise<"late">;cancel:()=>void}>=>{let timer:ReturnType<typeof setTimeout>|undefined;return {promise:new Promise<"late">(done=>{timer=setTimeout(()=>{done("late");},Math.max(0,milliseconds));timer.unref?.();}),cancel:()=>{clearTimeout(timer);}};};
 const mayRecover=():boolean=>abandoned===0||options.now()-abandonedAt>5*options.deadlineMs;
 const startProbe=():void=>{
  if(probing!==undefined){
   if(options.now()-probing.startedAt<=3*options.deadlineMs||leakedCount()>=leakedCallsMaximumV1)return;
   probing.orphan=true;leaks.set(probing,options.now());probing=undefined;
  }
  const entry:{promise:Promise<void>;startedAt:number;orphan:boolean}={promise:Promise.resolve(),startedAt:options.now(),orphan:false};
  const settle=(ok:boolean):void=>{
   if(entry.orphan){leaks.delete(entry);return;}
   probing=undefined;
   if(ok){if(state!=="ok"&&mayRecover())set("ok");}else set("unreachable");
  };
  entry.promise=Promise.resolve().then(options.probe).then(settle,()=>{settle(false);});
  probing=entry;
 };
 const abandon=():void=>{abandoned++;abandonedAt=options.now();set("stalled");};
 return {
  state:()=>state,
  since:()=>since,
  beat:()=>{beatMs=options.now();},
  outstanding:()=>(turning?1:0)+(calling?1:0)+(probing===undefined?0:1),
  latchedSince:()=>{if(state!=="ok")return since;return leakedCount()<leakedCallsMaximumV1?undefined:[...leaks.values()].sort((left,right)=>left-right)[leakedCallsMaximumV1-1];},
  async reachable(){
   startProbe();
   const current=probing;
   if(current===undefined)return state==="ok";
   const timer=wait(options.deadlineMs-(options.now()-current.startedAt));
   const winner=await Promise.race([current.promise.then(()=>"done" as const),timer.promise]);
   timer.cancel();
   if(winner==="late"&&probing===current&&state==="ok")set("stalled");
   return state==="ok";
  },
  async turn<T>(work:(signal:AbortSignal)=>Promise<T>,outer?:AbortSignal):Promise<StoreTurnV1<T>>{
   if(state!=="ok"||leakedCount()>=leakedCallsMaximumV1)return {status:"stalled"};
   if(turning)return {status:"busy"};
   turning=true;
   const controller=new AbortController(),relay=():void=>{controller.abort(outer?.reason);};
   if(outer?.aborted===true)relay();else outer?.addEventListener("abort",relay,{once:true});
   const running=Promise.resolve().then(()=>work(controller.signal));
   let stopped=false,handedOff=false,timer:ReturnType<typeof setTimeout>|undefined;
   const release=():void=>{turning=false;outer?.removeEventListener("abort",relay);};
   const token={},finish=():void=>{abandoned--;leaks.delete(token);release();startProbe();};
   try{
    return await new Promise<StoreTurnV1<T>>((resolveTurn,rejectTurn)=>{
     const watch=():void=>{
      if(stopped)return;
      startProbe();
      if(probing!==undefined&&options.now()-probing.startedAt>=options.deadlineMs&&options.now()-beatMs>=options.deadlineMs){
       stopped=true;handedOff=true;abandon();leaks.set(token,options.now());turning=false;controller.abort(new StoreStalledV1());
       running.then(finish,finish);
       resolveTurn({status:"stalled"});return;
      }
      timer=setTimeout(watch,Math.max(20,Math.min(1000,options.deadlineMs/4)));timer.unref?.();
     };
     timer=setTimeout(watch,Math.max(20,Math.min(1000,options.deadlineMs/4)));timer.unref?.();
     running.then(value=>{if(stopped)return;stopped=true;clearTimeout(timer);resolveTurn({status:"done",value});},error=>{if(stopped)return;stopped=true;clearTimeout(timer);rejectTurn(error);});
    });
   }finally{if(!handedOff)release();}
  },
  async call<T>(work:()=>Promise<T>):Promise<T>{
   if(state!=="ok"||calling||leakedCount()>=leakedCallsMaximumV1)throw new StoreStalledV1();
   calling=true;
   const running=Promise.resolve().then(work).then(value=>({value}),error=>({error})),timer=wait(options.deadlineMs),first=await Promise.race([running,timer.promise]);
   if(first==="late"){const token={};abandon();leaks.set(token,options.now());calling=false;running.then(()=>{abandoned--;leaks.delete(token);startProbe();});throw new StoreStalledV1();}
   timer.cancel();calling=false;
   if("error" in first)throw first.error;
   return first.value;
  }
 };
}

/** 🔁️ The recurrence tracker input: the clock, the window after which a repeated failure is announced again (60 s) and how many keys are remembered (256). */
export type FailuresOptionsV1=Readonly<{now:()=>number;windowMs?:number;capacity?:number}>;

/** 🔁️ Counts failures per key so that a recurring one never goes silent: the first occurrence is announced, a repeat only once per window (with its total count); `clear` forgets the key when the operation worked again, `summary` lists the failure kinds with their lifetime count and last time. */
/** 🧾️ One recent failure with its words: the key (`kind:detail`), the message (at most 300 characters), how often and when it was last noted. */
export type RecentFailureV1=Readonly<{key:string;message:string;count:number;lastMs:number}>;

export type FailuresV1={note(key:string,message:string,incomingWorktree?:boolean,nativeCode?:TargetSharingCodeV1,operation?:TargetSharingOperationV1,target?:RenameEpermTargetV1):Readonly<{announce:boolean;count:number}>;clear(key:string):void;recent(limit?:number):readonly RecentFailureV1[];has(key:string):boolean;summary(limit?:number):readonly FailureSummaryV1[];diagnostics(limit?:number):readonly FailureSummaryV1[];size():number;forgetOlderThan(milliseconds:number):number};

const blockedReasonKindsV1=new Set<string>(schema.definitions.BlockedReasons.const),targetSharingKindsV1=schema.definitions.TargetSharingKinds.const,targetSharingOperationKindsV1=schema.definitions.TargetSharingOperationKinds.const,renameEpermTargetKindsV1=schema.definitions.RenameEpermTargetKinds.const;

/** 🏭️ Creates a recurrence tracker. Supplemental blocked details fill spare report slots after totals. Native target sharing codes and operations follow the existing reasons and incoming subset. */
export function createFailuresV1(options:FailuresOptionsV1):FailuresV1{
 const window=options.windowMs??60_000,capacity=options.capacity??256,entries=new Map<string,{count:number;lastMs:number;announcedMs:number}>(),kinds=new Map<string,{count:number;lastMs:number}>(),blocked=new Map<string,{count:number;lastMs:number}>();
 const sharingReason="blocked-sharing-violation";
 const sharingCodes=new Map<string,{count:number;lastMs:number}>(),sharingOperations=new Map<string,{count:number;lastMs:number}>(),renameEpermTargets=new Map<string,{count:number;lastMs:number}>();
 const record=(counts:Map<string,{count:number;lastMs:number}>,kind:string,lastMs:number):void=>{counts.set(kind,{count:(counts.get(kind)?.count??0)+1,lastMs});};
 const incomingSharing={kind:schema.definitions.IncomingWorktreeSharingKind.const,count:0,lastMs:0};
 const rank=(left:FailureSummaryV1,right:FailureSummaryV1):number=>right.lastMs-left.lastMs||(left.kind<right.kind?-1:1);
 const rows=(items:ReadonlyMap<string,{count:number;lastMs:number}>):FailureSummaryV1[]=>[...items].map(([kind,value])=>({kind,...value}));
 const summary=(limit=8):readonly FailureSummaryV1[]=>[...rows(kinds).filter(item=>item.kind!=="loop-blocked"),...blockedFailuresV1()].sort(rank).slice(0,limit);
 const words=new Map<string,string>(),recentLimit=16;
 const kindOf=(key:string):string=>{const head=key.split(":")[0]!.toLowerCase().replace(/[^a-z0-9-]/gu,"-").replace(/^[^a-z]+/u,"");return (head===""?"failure":head).slice(0,40);};
 return {
  recent(limit=recentLimit){return [...words].slice(-limit).reverse().map(([key,message])=>({key:key.slice(0,200),message,count:entries.get(key)?.count??1,lastMs:entries.get(key)?.lastMs??0}));},
  note(key,message,incomingWorktree,nativeCode,operation,target){
   const now=options.now(),category=kindOf(key),entry=entries.get(key)??{count:0,lastMs:now,announcedMs:-Infinity},kind=kinds.get(category)??{count:0,lastMs:now};
   entry.count++;entry.lastMs=now;kind.count++;kind.lastMs=now;
   if(category==="blocked"){
    const candidate=message.length<=32?message.toLowerCase():"other",reason="blocked-"+(blockedReasonKindsV1.has(candidate)?candidate:"other");
    record(blocked,reason,now);
    if(reason===sharingReason){
     if(nativeCode!==undefined){
      record(sharingCodes,targetSharingKindsV1[nativeCode],now);
      if(operation!==undefined)record(sharingOperations,targetSharingOperationKindsV1[operation],now);
      if(nativeCode==="EPERM"&&operation==="rename"&&target!==undefined)record(renameEpermTargets,renameEpermTargetKindsV1[target],now);
     }
     if(incomingWorktree){incomingSharing.count++;incomingSharing.lastMs=now;}
    }
   }
   const announce=entry.count===1||now-entry.announcedMs>=window;
   if(announce)entry.announcedMs=now;
   entries.delete(key);entries.set(key,entry);kinds.set(category,kind);
   if(category!=="loop-blocked"){words.delete(key);words.set(key,message.slice(0,300));if(words.size>recentLimit)words.delete(words.keys().next().value as string);}
   if(entries.size>capacity)entries.delete(entries.keys().next().value as string);
   return {announce,count:entry.count};
  },
  clear:key=>{entries.delete(key);},
  has:key=>entries.has(key),
  size:()=>entries.size,
  summary,
  diagnostics(limit=8){
   const totals=summary(limit);
   if(totals.length>=limit||!totals.some(row=>row.kind==="blocked"))return totals;
   const details=[...totals,...rows(blocked).sort(rank).slice(0,limit-totals.length)];
   if(details.length<limit&&incomingSharing.count>0)details.push({...incomingSharing});
   const targetRows=rows(renameEpermTargets).sort((left,right)=>right.count-left.count||rank(left,right));
   return [...details,...[...rows(sharingCodes).sort(rank),...rows(sharingOperations).sort(rank),...targetRows].slice(0,limit-details.length)];
  },
  forgetOlderThan(milliseconds){
   const limit=options.now()-milliseconds;
   let removed=0;
   for(const [key,entry] of entries)if(entry.lastMs<limit){entries.delete(key);removed++;}
   return removed;
  }
 };
}

/** 📌️ The proof policy of the lost-and-found, bound into the code snapshot at promotion time and never read from the schema while the module loads; the test proves it equals `Policy.disk.emergency.lostProof` of the mesh schema, which the emergency cleanup of the gate reads.
 * @see ../🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json */
export const LOST_PROOF_POLICY_V1=Object.freeze({machine:".cache/f/machine.json",manifest:".lost.json",maximumManifestBytes:16384,root:"v1",origins:"v1/origins",segments:"segments",segmentPattern:"^[0-9]{12}\\.jsonl$",chunkBytes:1048576,milliseconds:4000,maximumCandidates:2000});

/** 🔏️ Why a round of the lost-and-found stays (or `take`): `young`, `no-manifest`, `unproven` (no digest, or the kept file is not the size the manifest names), `store-unreadable`, `scan-timed-out` or `unpublished`. */
export type LostRoundVerdictV1="take"|"young"|"no-manifest"|"unproven"|"store-unreadable"|"scan-timed-out"|"unpublished";
/** 🔏️ Whether the store publishes the digest of a round. */
export type LostProofV1="published"|"unpublished"|"store-unreadable"|"timed-out";
/** 🧾️ What is known of one round: the manifest was whole, the digest and size it names, the size of the kept file. */
export type LostRoundFactsV1=Readonly<{whole:false}|{whole:true;digest:string;bytes:number;fileBytes:number}>;

/** 🔏️ Whether a round goes: only when it is old enough (`nowMs-writtenMs` at least `limitMs`) and its bytes are proven published. Twin of `reclaimLostVerdictV1` of the emergency cleanup of the gate, played by the same vectors.
 * @see ../🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🧽️reclaim/🧪️tests/🧫️fixtures/🔣️.json */
export function lostRoundVerdictV1(input:Readonly<{nowMs:number;writtenMs:number;whole:boolean;digest?:string;bytes?:number;fileBytes?:number;proof?:LostProofV1}>,limitMs:number):LostRoundVerdictV1{
 if(input.nowMs-input.writtenMs<limitMs)return "young";
 if(input.whole!==true)return "no-manifest";
 if(input.digest===undefined||input.digest===""||input.fileBytes!==input.bytes)return "unproven";
 return input.proof==="published"?"take":input.proof==="store-unreadable"?"store-unreadable":input.proof==="timed-out"?"scan-timed-out":"unpublished";
}

/** 🧾️ Reads the manifest of a round folder and looks at the kept file (no link is followed): `whole:false` for anything but the closed manifest of the layout with a plain file name and a plain kept file. */
export async function lostRoundFactsV1(directory:string,name:string):Promise<LostRoundFactsV1>{
 const policy=LOST_PROOF_POLICY_V1,folder=join(directory,name);
 try{
  const manifest=await lstat(join(folder,policy.manifest));
  if(!manifest.isFile()||manifest.size>policy.maximumManifestBytes)return {whole:false};
  const record=JSON.parse(await readFile(join(folder,policy.manifest),"utf8")) as Record<string,unknown>;
  const plain=(value:unknown):value is string=>typeof value==="string"&&value!==""&&value!=="."&&value!==".."&&value!==policy.manifest&&!/[\\/\u0000]/u.test(value);
  if(record===null||typeof record!=="object"||Array.isArray(record)||record.version!==1||typeof record.path!=="string"||record.path===""||typeof record.hlc!=="string"||typeof record.origin!=="string"||!plain(record.name)||!Number.isSafeInteger(record.bytes)||(record.bytes as number)<0||typeof record.sha256!=="string"||!/^(?:[0-9a-f]{64})?$/u.test(record.sha256))return {whole:false};
  const kept=await lstat(join(folder,record.name));
  return kept.isFile()?{whole:true,digest:record.sha256,bytes:record.bytes as number,fileBytes:kept.size}:{whole:false};
 }catch{return {whole:false};}
}

/** 🔑️ The digests of `wanted` that a chunk of journal bytes (whole lines) publishes: only as the `sha256` of a `put` event, never as `base` and never because a blob exists. Twin of `reclaimPutDigestsV1` of the gate. */
export function putDigestsV1(chunk:Buffer,wanted:ReadonlySet<string>,found:Set<string>):Set<string>{
 const key=Buffer.from('"sha256":"');let from=0;
 for(;;){
  const at=chunk.indexOf(key,from);if(at<0)break;
  from=at+key.length;
  if(chunk[from+64]!==0x22)continue;
  const digest=chunk.toString("latin1",from,from+64);
  if(!wanted.has(digest)||found.has(digest))continue;
  const start=chunk.lastIndexOf(10,at)+1,end=chunk.indexOf(10,at),line=chunk.toString("latin1",start,end<0?chunk.length:end);
  if(line.includes('"operation":"put"'))found.add(digest);
 }
 return found;
}

/** 📚️ Which digests of `wanted` the journal of the store `storeRoot` publishes as the content of a `put` event: the segments `<store>/v1/origins/<origin>/segments/<12 digits>.jsonl` of all origins, newest first by write time, in chunks of whole lines. `state` is `complete`, `store-unreadable` (no `v1`, or any read error but a missing file) or `timed-out` (`deadline`); the digests in `found` are proven in every state. A blob of the store proves nothing. Twin of `reclaimPublishedV1` of the gate. Read-only. */
export async function publishedDigestsV1(storeRoot:string,wanted:ReadonlySet<string>,deadline:number):Promise<Readonly<{state:"complete"|"store-unreadable"|"timed-out";found:ReadonlySet<string>}>>{
 const policy=LOST_PROOF_POLICY_V1,found=new Set<string>(),result=(state:"complete"|"store-unreadable"|"timed-out")=>({state,found}),missing=(error:unknown):boolean=>["ENOENT","ENOTDIR"].includes((error as {code?:string}).code??"");
 try{await stat(join(storeRoot,policy.root));}catch{return result("store-unreadable");}
 try{
  const origins=join(storeRoot,...policy.origins.split("/")),pattern=new RegExp(policy.segmentPattern,"u"),files:{file:string;at:number}[]=[];
  for(const origin of await readdir(origins)){
   let names:string[];try{names=await readdir(join(origins,origin,policy.segments));}catch(error){if(missing(error))continue;return result("store-unreadable");}
   for(const name of names)if(pattern.test(name)){const file=join(origins,origin,policy.segments,name);try{files.push({file,at:(await stat(file)).mtimeMs});}catch(error){if(!missing(error))return result("store-unreadable");}}
  }
  files.sort((left,right)=>right.at-left.at||(left.file<right.file?-1:1));
  const buffer=Buffer.alloc(policy.chunkBytes);
  for(const {file} of files){
   let handle;
   try{
    handle=await open(file,"r");
    let carry=Buffer.alloc(0);
    for(;;){
     if(Date.now()>=deadline)return result("timed-out");
     const {bytesRead}=await handle.read(buffer,0,buffer.length,null),data=Buffer.concat([carry,buffer.subarray(0,bytesRead)]),cut=bytesRead===0?data.length:data.lastIndexOf(10)+1;
     putDigestsV1(data.subarray(0,cut),wanted,found);
     carry=data.subarray(cut);
     if(bytesRead===0)break;
    }
   }catch(error){if(!missing(error))return result("store-unreadable");}
   finally{await handle?.close().catch(()=>undefined);}
   if(found.size===wanted.size)return result("complete");
  }
  return result("complete");
 }catch{return result("store-unreadable");}
}

/** 🧹️ Removes preserved overwritten files, the rounds `<13-digit ms>-…` of the lost-and-found, that are older than `retainMs` by the later of the time in their name (the fleet event, not the write) and the write time of the folder, and only when their content is proven published (`lostRoundVerdictV1`: the sha256 of the manifest is the content of a `put` event of the journal of the store); oldest first, at most `maxEntries` a pass. A round that is not proven stays, so an unreadable store or a check that ran out of time (`LOST_PROOF_POLICY_V1.milliseconds`) removes nothing. `storeRoot` defaults to the one of the `machine.json` beside `directory`. Returns how many directories were removed. */
export async function pruneLostV1(directory:string,options:Readonly<{now:number;retainMs:number;maxEntries:number;storeRoot?:string}>):Promise<number>{
 const policy=LOST_PROOF_POLICY_V1,names=(await readdir(directory).catch(()=>[] as string[])).filter(name=>/^[0-9]{13}-/u.test(name)).sort();
 const old:string[]=[],written=new Map<string,number>();
 for(const name of names){
  const info=await lstat(join(directory,name)).catch(()=>undefined);
  if(info===undefined||!info.isDirectory())continue;
  const at=Math.max(Number(name.slice(0,13)),info.mtimeMs);
  if(options.now-at>options.retainMs){old.push(name);written.set(name,at);}
 }
 const storeRoot=options.storeRoot??await readFile(join(dirname(directory),"machine.json"),"utf8").then(text=>(JSON.parse(text) as {storeRoot?:unknown}).storeRoot,()=>undefined);
 const facts=new Map<string,LostRoundFactsV1>(),wanted=new Set<string>();
 for(const name of old.slice(0,policy.maximumCandidates)){
  const fact=await lostRoundFactsV1(directory,name);facts.set(name,fact);
  if(fact.whole&&fact.digest!==""&&fact.bytes===fact.fileBytes)wanted.add(fact.digest);
 }
 const answer=wanted.size===0?{state:"complete" as const,found:new Set<string>()}:typeof storeRoot==="string"&&storeRoot!==""?await publishedDigestsV1(storeRoot,wanted,Date.now()+policy.milliseconds):{state:"store-unreadable" as const,found:new Set<string>()};
 let removed=0;
 for(const name of old){
  if(removed>=options.maxEntries)break;
  const fact=facts.get(name),proof:LostProofV1|undefined=fact===undefined?"timed-out":fact.whole?answer.found.has(fact.digest)?"published":answer.state==="complete"?"unpublished":answer.state==="timed-out"?"timed-out":"store-unreadable":undefined;
  const verdict=lostRoundVerdictV1({nowMs:options.now,writtenMs:written.get(name)!,whole:fact?.whole===true,...fact?.whole===true?{digest:fact.digest,bytes:fact.bytes,fileBytes:fact.fileBytes}:{},...proof===undefined?{}:{proof}},options.retainMs);
  if(verdict==="take"){await rm(join(directory,name),{recursive:true,force:true});removed++;}
 }
 return removed;
}

/** 📜️ Rotates a log file that this process does not own exclusively (a service manager keeps it open for appending): when it exceeds `maxBytes` its last `keepBytes` bytes are kept as `<file>.1` and the file is truncated in place, which appending writers survive; returns whether it rotated. */
export async function rotateLogV1(file:string,options:Readonly<{maxBytes:number;keepBytes:number}>):Promise<boolean>{
 const info=await stat(file).catch(()=>undefined);
 if(info===undefined||!info.isFile()||info.size<=options.maxBytes)return false;
 const handle=await open(file,"r");
 let tail:Buffer;
 try{
  const length=Math.min(options.keepBytes,info.size);
  tail=Buffer.alloc(length);
  let done=0;
  while(done<length){const {bytesRead}=await handle.read(tail,done,length-done,info.size-length+done);if(bytesRead===0)break;done+=bytesRead;}
  tail=tail.subarray(0,done);
 }finally{await handle.close();}
 const temporary=`${file}.${tokenOf()}.tmp`;
 await writeFile(temporary,tail);await rename(temporary,`${file}.1`);await truncate(file,0);
 return true;
}

/** 📐️ Which service logs the service manager only appends to, and their bounds. @see ./🧬️schema/🔣️.json */
export const serviceLogPolicyV1=schema.definitions.ServiceLogPolicy.const;

/** 📜️ Rotates every service log of `platform` below `home` with {@link rotateLogV1}; a platform whose service manager keeps its own journal has none. Answers the rotated files. */
export async function rotateServiceLogsV1(platform:NodeJS.Platform=process.platform,home:string=homedir(),policy:typeof serviceLogPolicyV1=serviceLogPolicyV1):Promise<readonly string[]>{
 const directory=(policy.directory as Readonly<Record<string,readonly string[]>>)[platform];
 if(directory===undefined)return[];
 const rotated:string[]=[];
 for(const name of policy.files){const file=join(home,...directory,name);if(await rotateLogV1(file,policy).catch(()=>false))rotated.push(file);}
 return rotated;
}

/** 💓️ The heartbeat of its own timer: the record to write while a long turn runs (the last health with `wallMs` renewed and `sweep` saying `verifying` since the first pulse), or `undefined` while the last record is younger than `minimumMilliseconds`. */
export function healthPulseV1(last:HealthV1,wallMs:number,phase:string,minimumMilliseconds:number):HealthV1|undefined{
 if(wallMs-last.wallMs<minimumMilliseconds)return undefined;
 return {...last,wallMs,sweep:{state:"verifying",phase,sinceMs:last.sweep?.sinceMs??last.wallMs}};
}

/** 📍️ The path of the health file the daemon keeps for `status`. */
export function healthPathV1(root:string):string{return join(root,".cache","f","health.json");}

/** 🧺️ `health` without the findings that break `Finding`, at most as many of the others as `Health` lists, and one sentence per dropped one (twin of the Rust `sift`). */
export function siftFindingsV1(health:HealthV1):Readonly<{health:HealthV1;dropped:readonly string[]}>{
 const {findings,...rest}=health,kept:HealthFindingV1[]=[],dropped:string[]=[];
 for(const [index,finding] of (findings??[]).entries()){
  try{requireResilienceShapeV1("Finding",finding,`findings[${index}] ${finding.kind} ${finding.origin}`);kept.push(finding);}catch(error){dropped.push((error as Error).message);}
 }
 return {health:kept.length===0?rest:{...rest,findings:kept.slice(0,schema.definitions.Health.properties.findings.maxItems)},dropped};
}

/** ✍️ Replaces the health file through tmp + rename; it is advisory, so there is no fsync. Answers the findings it had to drop. */
export async function writeHealthV1(root:string,health:HealthV1):Promise<readonly string[]>{
 const sifted=siftFindingsV1(health);
 requireResilienceShapeV1("Health",sifted.health,"Closed health required");
 const file=healthPathV1(root),temporary=`${file}.${tokenOf()}.tmp`;
 await mkdir(dirname(file),{recursive:true});
 try{await writeFile(temporary,JSON.stringify(sifted.health));await rename(temporary,file);}catch(error){await rm(temporary,{force:true});throw error;}
 return sifted.dropped;
}

/** 👀️ Reads the health file; `undefined` when it is missing, torn or invalid. */
export async function readHealthV1(root:string):Promise<HealthV1|undefined>{
 try{
  const value=JSON.parse(await readFile(healthPathV1(root),"utf8")) as unknown;
  requireResilienceShapeV1("Health",value,"Closed health required");
  return value as HealthV1;
 }catch{return undefined;}
}

/** 🚫️ One path this machine refuses to carry, with the reason and the wall time it was last refused. */
export type RefusedPathV1=Readonly<{path:string;reason:string;wallMs:number}>;

/** 🚫️ The record of refused paths (`.cache/f/refused-paths.json`): `total` counts the refusals of paths that were not among the `recent` ones, `recent` keeps the `REFUSED_PATH_LIMIT_V1` newest distinct ones, newest last. */
export type RefusedPathsV1=Readonly<{version:1;total:number;recent:readonly RefusedPathV1[]}>;

/** 🚫️ How many distinct refused paths the record keeps. */
export const REFUSED_PATH_LIMIT_V1=200;

/** 📍️ The path of the refusal record the daemon keeps for `status`. */
export function refusedPathsPathV1(root:string):string{return join(root,".cache","f","refused-paths.json");}

/** 🚫️ Adds a refusal to the record without changing it in place: a path already in `recent` moves to the end with its new reason and time, a path not in `recent` counts into `total`, and the oldest entries beyond `REFUSED_PATH_LIMIT_V1` drop out. Paths longer than the schema allows are cut. */
export function noteRefusedPathV1(record:RefusedPathsV1,path:string,reason:string,wallMs:number):RefusedPathsV1{
 const kept=record.recent.filter(item=>item.path!==path),fresh=kept.length===record.recent.length,entry:RefusedPathV1={path:path.slice(0,4096),reason:reason.slice(0,200),wallMs};
 return {version:1,total:record.total+(fresh?1:0),recent:[...kept,entry].slice(-REFUSED_PATH_LIMIT_V1)};
}

/** 🚫️ The empty refusal record. */
export const NO_REFUSED_PATHS_V1:RefusedPathsV1={version:1,total:0,recent:[]};

/** ✍️ Replaces the refusal record through tmp + rename; it is advisory, so there is no fsync. */
export async function writeRefusedPathsV1(root:string,record:RefusedPathsV1):Promise<void>{
 requireResilienceShapeV1("RefusedPaths",record,"Closed refused paths required");
 const file=refusedPathsPathV1(root),temporary=`${file}.${tokenOf()}.tmp`;
 await mkdir(dirname(file),{recursive:true});
 try{await writeFile(temporary,JSON.stringify(record));await rename(temporary,file);}catch(error){await rm(temporary,{force:true});throw error;}
}

/** 👀️ Reads the refusal record; `undefined` when it is missing, torn or invalid. */
export async function readRefusedPathsV1(root:string):Promise<RefusedPathsV1|undefined>{
 try{
  const value=JSON.parse(await readFile(refusedPathsPathV1(root),"utf8")) as unknown;
  requireResilienceShapeV1("RefusedPaths",value,"Closed refused paths required");
  return value as RefusedPathsV1;
 }catch{return undefined;}
}

/** 🕰️ The code this machine has run: digest and the time it was first run successfully, and the digests it refused. Kept in `.cache/f/k/history.json` (at most 64 runs, 64 refusals). */
export type RunHistoryV1=Readonly<{version:1;runs:readonly Readonly<{digest:string;firstMs:number}>[];refused:readonly string[]}>;

const historyPath=(root:string):string=>join(codeDirectoryV1(root),"history.json");

/** 👀️ Reads the run history; empty when there is none or it is torn. */
export async function readRunHistoryV1(root:string):Promise<RunHistoryV1>{
 try{
  const value=JSON.parse(await readFile(historyPath(root),"utf8")) as unknown;
  requireResilienceShapeV1("History",value,"Closed run history required");
  return value as RunHistoryV1;
 }catch{return {version:1,runs:[],refused:[]};}
}

async function writeRunHistoryV1(root:string,history:RunHistoryV1):Promise<void>{
 const file=historyPath(root),temporary=`${file}.${tokenOf()}.tmp`;
 await mkdir(dirname(file),{recursive:true});
 try{await writeFile(temporary,JSON.stringify(history));await rename(temporary,file);}catch(error){await rm(temporary,{force:true});throw error;}
}

/** ✍️ Records that this machine ran `digest` successfully; the first time is kept. Returns the new history. */
export async function recordRunV1(root:string,digest:string,now:number=Date.now()):Promise<RunHistoryV1>{
 const history=await readRunHistoryV1(root);
 if(history.runs.some(run=>run.digest===digest))return history;
 const next:RunHistoryV1={version:1,runs:[...history.runs,{digest,firstMs:now}].slice(-64),refused:history.refused};
 await writeRunHistoryV1(root,next);
 return next;
}

/** ↩️ Removes a digest from the refused list of this machine (a refusal that the machine itself has disproved by running the code). Returns the new history. */
export async function withdrawRefusedV1(root:string,digest:string):Promise<RunHistoryV1>{
 const history=await readRunHistoryV1(root);
 if(!history.refused.includes(digest))return history;
 const next:RunHistoryV1={version:1,runs:history.runs,refused:history.refused.filter(item=>item!==digest)};
 await writeRunHistoryV1(root,next);
 return next;
}

/** 🚫️ Records a digest the self-check rejected. */
export async function recordRefusedV1(root:string,digest:string):Promise<RunHistoryV1>{
 const history=await readRunHistoryV1(root);
 if(history.refused.includes(digest))return history;
 const next:RunHistoryV1={version:1,runs:history.runs,refused:[...history.refused,digest].slice(-64)};
 await writeRunHistoryV1(root,next);
 return next;
}

/** 🔙️ Why code on disk must not be adopted automatically, or `undefined`: its digest was refused before, or it was run before and has been superseded by the code that runs now (a revert, for instance by an older copy of the files arriving from a machine that republishes its stale tree). */
export function suspectCodeV1(history:RunHistoryV1,running:string,digest:string):string|undefined{
 if(history.refused.includes(digest))return "refused before";
 const was=history.runs.find(run=>run.digest===digest),now=history.runs.find(run=>run.digest===running);
 if(was!==undefined&&digest!==running&&(now===undefined||was.firstMs<now.firstMs))return "ran before and was superseded (revert)";
 return undefined;
}

/** 🚦️ The start-time verdict on the code of a worktree: the reason to prefer a sealed snapshot over it, or `null`. The digest is computed by the caller. */
export async function startRejectionV1(root:string,digest:string):Promise<string|null>{
 const history=await readRunHistoryV1(root),newest=history.runs.at(-1);
 return suspectCodeV1(history,newest?.digest??"",digest)??null;
}

/** 🧠️ One memory sample of the daemon process in megabytes: its footprint (the resident set where the footprint cannot be read), the JavaScript heap with its typed arrays, the resident set, and the budget that `MemoryBudget` of the replica schema allows it for the paths it holds. */
export type MemorySampleV1=Readonly<{footprintMegabytes:number;heapMegabytes:number;residentMegabytes:number;budgetMegabytes:number}>;

/** 💓️ What the watchdog thread of a running daemon writes every second to `.cache/f/boot/beat.json`, from a thread that a blocked event loop cannot stop: the process, the boot stage that supervises it, the phase (`boot` while the code loads, `open` while the state opens, `run` once the daemon started), the code it runs and where that came from (`worktree`, `snapshot` or `store`), how long the event loop has not answered (`lagMs`) and what the main thread last declared it was doing (`activity`, see `activityV1`). */
export type BeatV1=Readonly<{version:1;pid:number;startMs:number;parent:number;startedMs:number;wallMs:number;phase:"boot"|"open"|"run";base:string;source:"worktree"|"snapshot"|"store";lagMs:number;activity?:string;longestMs?:number;longestActivity?:string;memory?:MemorySampleV1;turns?:number}>;

/** 🪂️ The guard of a machine that runs a fallback code instead of the code of its worktree: where the code came from and why the worktree code was not used. */
export type FallbackV1=Readonly<{guard:"code-fallback";source:"snapshot"|"store";reason:string}>;

/** 📍️ The path of the beat file. */
export function beatPathV1(root:string):string{return join(root,".cache","f","boot","beat.json");}

const staleBeatMilliseconds=20_000;

/** 👀️ Reads the beat of a daemon that lives: the file is valid, its process exists and its last write is at most 20 s old. A daemon whose event loop is blocked still has such a beat, which is how `status` and the lock tell a busy daemon from a dead one. */
export async function readBeatV1(root:string,now:number=Date.now()):Promise<BeatV1|undefined>{
 try{
  const value=JSON.parse(await readFile(beatPathV1(root),"utf8")) as unknown;
  requireResilienceShapeV1("Beat",value,"Closed beat required");
  const beat=value as BeatV1;
  return processHolderAliveV1(beat)&&now-beat.wallMs<=staleBeatMilliseconds?beat:undefined;
 }catch{return undefined;}
}

/** 🪂️ Reads the fallback guard that the boot stage hands to the daemon in `SEMIO_FLEET_CODE_FALLBACK`; `undefined` when the daemon runs the code of its worktree or the value is not a closed guard. */
export function readFallbackV1(environment:Readonly<Record<string,string|undefined>>):FallbackV1|undefined{
 const raw=environment.SEMIO_FLEET_CODE_FALLBACK;
 if(raw===undefined||raw==="")return undefined;
 try{const value=JSON.parse(raw) as unknown;requireResilienceShapeV1("Fallback",value,"Closed fallback required");return value as FallbackV1;}catch{return undefined;}
}

/** 🏷️ What the main thread of the daemon can declare it is doing, in the order of the shared slot: the watchdog thread copies the last declaration into every beat, so the boot stage knows where a blocked loop sat without a stack. */
export const activityNamesV1=["idle","open","follow","publish","walk","hot","sweep","file","attest","sidecars","health","tend","maintain","compact","git","drift","hash","journal","persist","settle"] as const;

/** 🏷️ The declarable activities. */
export type ActivityV1=typeof activityNamesV1[number];

const turnsSymbol=Symbol.for("semio.fleet.turns"),activitySymbol=Symbol.for("semio.fleet.activity"),restartSymbol=Symbol.for("semio.fleet.blockedRestart");

const memorySymbol=Symbol.for("semio.fleet.memory");

/** 🧠️ Hands the latest memory sample of the main thread to the watchdog, which writes it into the next beats (a no-op where no watchdog runs, as in tests and one-shot commands). */
export function memoryV1(sample:MemorySampleV1):void{
 (globalThis as unknown as Record<symbol,((sample:MemorySampleV1)=>void)|undefined>)[memorySymbol]?.(sample);
}

/** 🐌️ Hands the number of completed turns of the daemon loop to the watchdog, which writes it into the beats; the boot stage ends a daemon whose number stays the same for the stall limit (`Stall` of this schema). A no-op where no watchdog runs. */
export function progressV1(turns:number):void{
 (globalThis as unknown as Record<symbol,((turns:number)=>void)|undefined>)[turnsSymbol]?.(turns);
}

/** 🏷️ Declares what the main thread is about to do (one store into the shared slot of the watchdog; a no-op where no watchdog runs, as in tests and one-shot commands). */
export function activityV1(name:ActivityV1):void{
 (globalThis as unknown as Record<symbol,((name:ActivityV1)=>void)|undefined>)[activitySymbol]?.(name);
}

/** 🧱️ The blocks of the event loop that this process recorded (`kind` `loop-blocked`, how often and when last: the boot stage counts every wake-up that came `blockMs` or more too late) and the ends that the boot stage made of earlier daemons of this machine (`kind` `loop-blocked-restart`, how often and when last, and `loop-blocked-in-<activity>` for the activity the last blocked daemon sat in, so the fleet report names what blocks a machine without reading its disk). Empty when none happened. */
export function blockedFailuresV1():readonly FailureSummaryV1[]{
 const holder=globalThis as unknown as Record<symbol,{count:number;lastMs:number;activity?:string;stalled?:boolean}|undefined>,found=holder[Symbol.for("semio.fleet.blocked")],ended=holder[restartSymbol],stem=ended?.stalled===true?"stalled-restart":"loop-blocked-restart";
 return [...found===undefined||found.count===0?[]:[{kind:"loop-blocked",count:found.count,lastMs:found.lastMs}],...ended===undefined||ended.count===0?[]:[{kind:stem,count:ended.count,lastMs:ended.lastMs},...ended.activity===undefined?[]:[{kind:(ended.stalled===true?"stalled-restart-in-":"loop-blocked-in-")+ended.activity,count:ended.count,lastMs:ended.lastMs}]]];
}

/** 📍️ The path of the record that the boot stage leaves when it ends a blocked daemon. */
export function blockedRestartPathV1(root:string):string{return join(root,".cache","f","boot","loop-blocked-restart.json");}

/** 📖️ Reads the record of the last end of a blocked daemon; `undefined` when there is none or it is not closed. */
export async function readBlockedRestartV1(root:string):Promise<BlockedRestartV1|undefined>{
 try{
  const value=JSON.parse(await readFile(blockedRestartPathV1(root),"utf8")) as unknown;
  requireResilienceShapeV1("BlockedRestart",value,"Closed blocked-restart record required");
  return value as BlockedRestartV1;
 }catch{return undefined;}
}

/** 🪦️ What the boot stage records before it ends a daemon whose event loop stayed blocked (or whose watchdog fell silent) in the run phase: the running count on this machine, the process, the lag, what the main thread declared it was doing, the longest block the watchdog measured (`longestMs` and the activity it sat in), and the stack sample taken from outside (`sample`, a file name below `.cache/f/boot`, null where the platform has no sampler). */
export type BlockedRestartV1=Readonly<{version:1;count:number;streak?:number;pid:number;wallMs:number;lagMs:number;phase:"boot"|"open"|"run";reason:"blocked"|"silent"|"stalled";diagnostics?:string;judge?:string;activity:string|null;sample:string|null;longestMs?:number;longestActivity?:string|null}>;

/** 🗄️ The directory of the code snapshots below a store root: `<store>/v1/bootstrap/code/<digest>/{sealed.json,files/}`, the layout of a local sealed snapshot, so one verification reads both. */
export function storeCodeDirectoryV1(store:string):string{return join(store,"v1","bootstrap","code");}

/** 📚️ Lists the valid code snapshots of a store, newest first. */
export async function listStoreCodeV1(store:string):Promise<CodeSnapshotV1[]>{
 const base=storeCodeDirectoryV1(store),found:CodeSnapshotV1[]=[];
 for(const name of await readdir(base).catch(()=>[] as string[])){
  if(!/^[0-9a-f]{64}$/u.test(name))continue;
  try{
   const seal=JSON.parse(await readFile(join(base,name,"sealed.json"),"utf8")) as unknown;
   requireResilienceShapeV1("SealedCode",seal,"Closed sealed code required");
   if((seal as SealedCodeV1).digest===name)found.push({digest:name,createdMs:(seal as SealedCodeV1).createdMs,directory:join(base,name)});
  }catch{}
 }
 return found.sort((left,right)=>right.createdMs-left.createdMs||(left.digest<right.digest?-1:1));
}

/** 📌️ The pins of a store: `<store>/v1/bootstrap/event-pins.json` maps an event schema version to the digest of the code snapshot that reads it. It is a plain file beside the snapshots, so a reader that cannot parse the newest events can still find the code that can; a pinned snapshot is never pruned. */
export type EventPinsV1=Readonly<{version:1;pins:Readonly<Record<string,string>>}>;

/** 📌️ Reads the pins of a store; none when the file is absent or not of this shape. */
export async function readEventPinsV1(store:string):Promise<Readonly<Record<string,string>>>{
 try{
  const record=JSON.parse(await readFile(join(storeCodeDirectoryV1(store),"..","event-pins.json"),"utf8")) as EventPinsV1;
  if(record.version!==1||typeof record.pins!=="object"||record.pins===null)return {};
  return Object.fromEntries(Object.entries(record.pins).filter(([key,digest])=>/^[0-9]+$/u.test(key)&&/^[0-9a-f]{64}$/u.test(digest)));
 }catch{return {};}
}

/** 📌️ Pins `digest` as the code that reads event version `version` (default: the version this code writes), atomically replacing the file. */
export async function pinEventVersionV1(store:string,digest:string,version:number=eventVersionV1):Promise<void>{
 const file=join(storeCodeDirectoryV1(store),"..","event-pins.json"),pins={...await readEventPinsV1(store),[String(version)]:digest},temporary=`${file}.${process.pid}-${tokenOf()}.tmp`;
 await mkdir(dirname(file),{recursive:true});
 await writeFile(temporary,JSON.stringify({version:1,pins}));
 await rename(temporary,file);
}

/** 🗂️ The snapshots to try, best first: the pin of the highest event version, then the others newest first. */
export async function listStoreCodeForUpgradeV1(store:string):Promise<CodeSnapshotV1[]>{
 const all=await listStoreCodeV1(store),pins=await readEventPinsV1(store),top=Object.keys(pins).map(Number).sort((left,right)=>right-left)[0],pinned=top===undefined?undefined:pins[String(top)];
 return pinned===undefined?all:[...all.filter(item=>item.digest===pinned),...all.filter(item=>item.digest!==pinned)];
}

/** ⏲️ Maximum interval between retries of an otherwise eligible snapshot publication. */
export const CODE_SNAPSHOT_PUBLICATION_RETRY_MAXIMUM_V1=schema.definitions.CodeSnapshotPublicationPolicy.const.retryMaximumMilliseconds;

/** 🕰️ How old the newest snapshot of the store may be before a running daemon publishes its own. */
export const CODE_SNAPSHOT_STALE_MILLISECONDS_V1=schema.definitions.CodeSnapshotPublicationPolicy.const.staleMilliseconds;

/** 🔁️ The restart rhythm of a daemon on a live shared tree: stable time before the self-check, and the longest wait on a tree that never rests. */
export const CODE_RESTART_POLICY_V1=schema.definitions.CodeRestartPolicy.const;

/** 🥇️ When a daemon first looks at sharing its code: after the publication delay, but never later than two minutes after boot, so the staleness rule can act on a fresh daemon. */
export function codeSharingFirstAtV1(bootMs:number,publishAfterMs:number):number{return bootMs+Math.min(publishAfterMs,120_000);}

/** 🕰️ Whether the newest valid snapshot of the store is at least `staleMs` old (or there is none). */
export async function codeSnapshotStaleV1(store:string,wallMs:number,staleMs:number=CODE_SNAPSHOT_STALE_MILLISECONDS_V1):Promise<boolean>{
 const newest=(await listStoreCodeV1(store))[0];
 return newest===undefined||wallMs-newest.createdMs>=staleMs;
}

/** 📶️ How a long store walk over a snapshot reports that it still moves (`beat`, once per file, so a store guard turn does not abandon a slow but working upload) and is stopped (`signal`, checked before each file, so an abandoned publication ends at the next file instead of running beside its retry). */
export type CodeStoreProgressV1=Readonly<{signal?:AbortSignal;beat?:()=>void}>;

/** 📤️ Publishes the sealed local snapshot of `digest` to the store so that a machine whose worktree code and local snapshots are all unusable can fetch working code: the files are re-verified against their seal, copied into a private `.tmp-` directory next to the target with `sealed.json` written last, and renamed into `<store>/v1/bootstrap/code/<digest>`, so a snapshot in the store either is complete or does not exist. A present intact snapshot is left alone, a damaged one is replaced. Every file read or written beats `progress`, and an aborted publication removes its `.tmp-` directory and returns `aborted`, so a caller under a store guard never has two publications of one machine copying at once. */
export async function publishCodeSnapshotV1(options:Readonly<{root:string;store:string;digest:string;originId:string}>,progress:CodeStoreProgressV1={}):Promise<Readonly<{published:boolean;reason:string|null}>>{
 const local=codeSnapshotDirectoryV1(options.root,options.digest),base=storeCodeDirectoryV1(options.store),target=join(base,options.digest),aborted=()=>progress.signal?.aborted===true;
 const broken=await verifyCodeSnapshotV1(local);
 if(broken!==null)return {published:false,reason:`local snapshot: ${broken}`};
 const present=await verifyCodeSnapshotV1(target,progress);
 if(present===null)return {published:false,reason:"present"};
 if(aborted())return {published:false,reason:"aborted"};
 const temporary=join(base,`.tmp-${options.originId}-${tokenOf()}`),seal=JSON.parse(await readFile(join(local,"sealed.json"),"utf8")) as SealedCodeV1;
 try{
  for(const file of seal.files){
   progress.signal?.throwIfAborted();
   const destination=join(temporary,"files",...file.path.split("/"));
   await mkdir(dirname(destination),{recursive:true});
   await writeFile(destination,await readFile(join(local,"files",...file.path.split("/"))),{mode:file.executable?0o755:0o644});
   if(file.executable)await chmod(destination,0o755);
   progress.beat?.();
  }
  progress.signal?.throwIfAborted();
  const handle=await open(join(temporary,"sealed.json"),"w");
  try{await handle.writeFile(JSON.stringify(seal));await handle.sync();}finally{await handle.close();}
  const aside=join(base,`.tmp-${options.originId}-${tokenOf()}-old`);
  await rename(target,aside).catch(()=>undefined);
  try{await rename(temporary,target);}catch(error){await rm(aside,{recursive:true,force:true}).catch(()=>{});if(await verifyCodeSnapshotV1(target)!==null)throw error;await rm(temporary,{recursive:true,force:true});return {published:false,reason:"present"};}
  await rm(aside,{recursive:true,force:true}).catch(()=>{});
  await pinEventVersionV1(options.store,options.digest).catch(()=>{});
  return {published:true,reason:null};
 }catch(error){await rm(temporary,{recursive:true,force:true}).catch(()=>{});return {published:false,reason:aborted()?"aborted":(error instanceof Error?error.message:String(error)).slice(0,256)};}
}

/** 🧘️ Whether the daemon has been quiet long enough to share its code: no failure younger than `quietMs`, except the chronic per-path holds (`blocked`, `blocked-*`, `publish-held`) that a busy group server records on every turn and that say nothing about the code, so a server under load still shares its sealed code and the fleet can adopt it. */
export function codeSharingQuietV1(failures:readonly Readonly<{kind:string;lastMs:number}>[],wallMs:number,quietMs:number):boolean{
 return failures.every(item=>item.kind==="blocked"||item.kind.startsWith("blocked-")||item.kind==="publish-held"||wallMs-item.lastMs>=quietMs);
}

/** 🔒️ The digests of the snapshots that a reader streams right now: the leases (`CodeLease`, `Policy` `CodeLeasePolicy` of the schema) that have not expired and do not claim more than the maximum ahead; a lease file that is expired, torn or of another shape is no pin. */
export async function readCodeLeasesV1(store:string,now:number=Date.now()):Promise<ReadonlyMap<string,string[]>>{
 const base=storeCodeDirectoryV1(store),policy=schema.definitions.CodeLeasePolicy.const,held=new Map<string,string[]>();
 for(const name of await readdir(base).catch(()=>[] as string[])){
  if(!name.startsWith(policy.prefix))continue;
  try{
   const lease=JSON.parse(await readFile(join(base,name),"utf8")) as unknown;
   requireResilienceShapeV1("CodeLease",lease,"Closed code lease required");
   const {digest,expiresMs}=lease as {digest:string;expiresMs:number};
   if(expiresMs>now&&expiresMs-now<=policy.maximumMilliseconds)held.set(digest,[...held.get(digest)??[],name]);
  }catch{}
 }
 return held;
}

/** ✂️ Keeps the newest `keep` code snapshots of a store and every digest in `protect` (the digests that a live origin attests), every pinned digest and every digest that a reader streams under a live lease (`readCodeLeasesV1`), removes the others and every unfinished `.tmp-` directory older than an hour; returns the removed digests. */
export async function pruneStoreCodeV1(store:string,keep:number,protect:ReadonlySet<string>=new Set(),now:number=Date.now(),progress:CodeStoreProgressV1={}):Promise<string[]>{
 const base=storeCodeDirectoryV1(store),removed:string[]=[];
 const pinned=new Set(Object.values(await readEventPinsV1(store))),leased=await readCodeLeasesV1(store,now);
 for(const snapshot of (await listStoreCodeV1(store)).slice(Math.max(0,keep))){
  if(protect.has(snapshot.digest)||pinned.has(snapshot.digest)||leased.has(snapshot.digest))continue;
  progress.signal?.throwIfAborted();
  await rm(snapshot.directory,{recursive:true,force:true});removed.push(snapshot.digest);progress.beat?.();
 }
 for(const name of await readdir(base).catch(()=>[] as string[])){
  const lease=name.startsWith(schema.definitions.CodeLeasePolicy.const.prefix);
  if(!name.startsWith(".tmp-")&&!name.startsWith("._")&&!lease)continue;
  progress.signal?.throwIfAborted();
  const info=await stat(join(base,name)).catch(()=>undefined);
  if(info!==undefined&&now-info.mtimeMs>(lease?schema.definitions.CodeLeasePolicy.const.maximumMilliseconds:3_600_000)&&!(lease&&[...leased.values()].some(names=>names.includes(name))))await rm(join(base,name),{recursive:true,force:true});
  progress.beat?.();
 }
 return removed;
}

/** 🪞️ Copies the boot stage (`📜️script.ts` of the module) to `.cache/f/boot/stage.ts` with `stage.json` (its sha256), both through tmp + rename and the signature last, so the worktree entry, which prefers a copy whose hash matches the signature, never runs a torn copy. Called by `join` and `seed` (provisioning) and by a healthy daemon, so a machine that joined before the stage existed gets it from the next healthy daemon. Returns whether the copy changed. */
export async function installBootStageV1(root:string,script:string):Promise<Readonly<{installed:boolean}>>{
 const data=await readFile(script),digest=sha(data),directory=join(root,".cache","f","boot"),copy=join(directory,"stage.ts"),signature=join(directory,"stage.json");
 const known=await readFile(signature,"utf8").then(text=>(JSON.parse(text) as {sha256?:string}).sha256,()=>undefined),present=await readFile(copy).then(bytes=>sha(bytes),()=>undefined);
 if(known===digest&&present===digest)return {installed:false};
 await mkdir(directory,{recursive:true});
 const first=`${copy}.${tokenOf()}.tmp`,second=`${signature}.${tokenOf()}.tmp`;
 try{
  await writeFile(first,data);await rm(signature,{force:true});await rename(first,copy);
  await writeFile(second,JSON.stringify({version:1,sha256:digest,bytes:data.length,wallMs:Date.now()}));await rename(second,signature);
 }catch(error){await rm(first,{force:true});await rm(second,{force:true});throw error;}
 return {installed:true};
}

/** 🔁️ Re-exported from its own module so that a consumer of the yield alone does not load this replica self-check module. @see ./⏳️yielding/🟦️.ts */
export {yieldingV1} from "./⏳️yielding/🟦️.ts";

/** 🧱️ Re-exported from their own module so that a consumer of these alone does not load this replica self-check module. @see ./🧱️attestation-support/🟦️.ts */
export {importClosureV1,moduleSourcesV1,restartJitterMillisecondsV1,roleClosureV1,StoreStalledV1,withinDeadlineV1,type FailureSummaryV1,type RoleClosureV1,type SealHoleV1} from "./🧱️attestation-support/🟦️.ts";
