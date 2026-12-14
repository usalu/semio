import {capturedLoaderArgumentsV1} from "../../📥️source/🔏️closure/🍞️bun/🚚️launch/🟨️.mjs";
import{SqliteDatabaseV1}from"../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗃️sqlite/🟦️.ts";
import{partitionDigestVariableV1,partitionRootVariableV1,withPartitionRootsV1}from"../🔀️partition/📌️retention/🟦️.ts";
import{sealedEntryOfV1}from"../🟦️.ts";
import{TranspilerV1}from"../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🔬️source/🟦️.ts";
import{spawn}from"node:child_process";
import{dirname,posix}from"node:path";
import{unresolvedImportsOfSourceV1}from"../../📸️snapshot/🧱️module-cut/🟦️.ts";
import{appendFileSync,existsSync,mkdirSync,readFileSync,readdirSync,rmSync,statSync,writeFileSync}from"node:fs";
import{join,resolve}from"node:path";
import{availableParallelism,loadavg}from"node:os";
import{sealedCommandBudgetMillisecondsV1,sealedLoadBudgetMillisecondsV1,sealedMovedActionV1,sealedMovedRefusalV1,sealedPeerChangesV1,sealedTreesEqualV1,type SealedMovedRefusalV1}from"../✅️verification/🟦️.ts";
import{readLiveFileV1,sealedRestampV1,readSealedLoaderV1,sealedBlockedOfV1,sealedPointerOfV1,sealedChangesV1,sealedHashV1,sealedLanguagesV1,sealedNewestChangeV1,sealedPolicyV1,sealedRelativeV1,sealedTextV1,sealedTreeDriftV1,sealedTreeOfCaptureV1,readSealedBlockedV1,readSealedPointerV1,readSealedReceiptV1,readSealedSnapshotV1,writeSealedFileV1,type SealedBlockedV1,type SealedEntryV1,type SealedPointerV1,type SealedPolicyV1,type SealedReceiptV1,type SealedRowV1,type SealedStructureV1,type SealedTreeV1}from"../🟦️.ts";

/** 📸️ The snapshot a capture produced: the closed record the loader runs (`version`, `root`, `entry`, `files`) and what the capture remembered about the tree it read. */
export interface SealedCandidateV1{readonly snapshot:Readonly<{version:1;root:string;entry:string;files:readonly Readonly<{path:string;sha256:string;base64:string;imports:Readonly<Record<string,string>>}>[]}>;readonly structure?:SealedStructureV1}
/** 🔌️ Everything a promotion needs from its environment; a test replaces any of it. */
export interface SealedDepsV1{
 readonly capture:(signal:AbortSignal)=>Promise<SealedCandidateV1>;
 /** 🔒️ The candidate is one generation shared with other captures of the same promotion: it is not compared with the live tree, which may have moved since the generation was read. */
 readonly generation?:boolean;
 /** 🕰️ When that generation began to read files: a file whose live content differs from the generation's and that changed after this time keeps no live stamp in the receipt, so the entry reads as drifted and is promoted again instead of looking fresh with stale bytes. */
 readonly generationStartedMs?:number;
 readonly loader?:string;
 readonly load?:(text:string,digest:string,signal:AbortSignal)=>Promise<SealedLoadResultV1>;
 readonly environment?:Readonly<Record<string,string|undefined>>;
 readonly policy?:SealedPolicyV1;
 readonly signal?:AbortSignal;
 readonly now?:()=>number;
 readonly sleep?:(milliseconds:number,signal:AbortSignal)=>Promise<void>;
 readonly write?:(text:string)=>void;
 readonly step?:(name:string)=>void|Promise<void>;
 readonly pid?:number;
 readonly stage?:boolean;
 /** 🔏️ The promotion serves a command that runs only an implementation sealed from the current live tree: it never joins a promotion in flight and never takes a snapshot that is not fresh against the live tree as served; it waits for the lock and promotes again when the tree drifted meanwhile. */
 readonly current?:boolean;
}
/** 🧪️ The verdict of booting a candidate: it loaded (under which loader text, when that is not the one it was started with) or the place that blocks it. */
export type SealedLoadResultV1=Readonly<{ok:true;milliseconds:number;loader?:string}|{ok:false;rows:readonly SealedRowV1[];transient?:true;loadTimeout?:Readonly<{milliseconds:number;attempts:number}>}>;
/** 🚥️ How a resolution ended: the snapshot was fresh, refreshed or promoted, a stored one was served, the promotion is blocked, the tree is unstable or the lock is busy. */
export type SealedStatusV1="fresh"|"refreshed"|"promoted"|"served"|"blocked"|"unstable"|"load-timeout"|"busy"|"staged"|"moved"|"unstaged"|"no-lock";
/** 🏁️ What one resolution decided: the snapshot to run, why, and the notices it printed. */
export interface SealedResolutionV1{readonly status:SealedStatusV1;readonly pointer:SealedPointerV1;readonly text:string;readonly loader:string;readonly rows:readonly SealedRowV1[];readonly captures:number;readonly notices:readonly string[];readonly basedOn?:string|null;readonly moved?:Readonly<{reason:SealedMovedRefusalV1;paths:readonly string[]}>;readonly changes?:SealedReceiptV1["changes"]}

const never=new AbortController().signal;
const naps=(milliseconds:number,signal:AbortSignal):Promise<void>=>new Promise((accept,reject)=>{if(signal.aborted){reject(signal.reason);return;}const timer=setTimeout(()=>{signal.removeEventListener("abort",stop);accept();},milliseconds),stop=()=>{clearTimeout(timer);reject(signal.reason);};signal.addEventListener("abort",stop,{once:true});});
const codeOf=(path:string,policy:SealedPolicyV1)=>{const at=path.lastIndexOf(".");return at<0?undefined:policy.codeLoaders[path.slice(at)];};

/** 🌊️ The bilingual message of a JSON file that is empty: a writer has not finished it (or a crash cut it), so the tree is in flux and a capture waits and reads it again before it blocks. */
export const sealedFluxMessageV1=(policy:SealedPolicyV1=sealedPolicyV1):string=>sealedTextV1(["en"],"treeInFlux",{},policy)+" / "+sealedTextV1(["de"],"treeInFlux",{},policy);
/** 🌊️ The paths of the JSON files of a capture that hold no bytes. */
export const emptyJsonPathsV1=(files:readonly Readonly<{path:string;base64:string}>[]):readonly string[]=>files.filter(file=>file.path.endsWith(".json")&&Buffer.from(file.base64,"base64").toString("utf8").trim()==="").map(file=>file.path);
/** 🔬️ Parses every code file of a snapshot with the runtime's own transpiler and every JSON file with the JSON parser, and answers every place that does not parse (bounded): a half-finished edit is found here, before any command runs it. */
export function syntaxRowsOfSnapshotV1(files:readonly Readonly<{path:string;base64:string}>[],policy:SealedPolicyV1=sealedPolicyV1):readonly SealedRowV1[]{
 const rows:SealedRowV1[]=[],compilers=new Map<string,TranspilerV1>(),add=(path:string,line:number,column:number,message:string)=>{if(rows.length<policy.maximumBlockedRows)rows.push({path,line,column,message:message.replace(/\s+/gu," ").trim().replace(/\.+$/u,"").slice(0,300)||"syntax error"});};
 for(const file of files){
  const text=Buffer.from(file.base64,"base64").toString("utf8");
  if(file.path.endsWith(".json")){if(text.trim()===""){add(file.path,0,0,sealedFluxMessageV1(policy));continue;}try{JSON.parse(text);}catch(error){add(file.path,0,0,String((error as Error).message));}continue;}
  const loader=codeOf(file.path,policy);if(!loader)continue;
  let compiler=compilers.get(loader);if(!compiler){compiler=new TranspilerV1({loader,target:"runtime"});compilers.set(loader,compiler);}
  try{compiler.transformSync(text.replace(/^#![^\r\n]*/u,""));}catch(error){
   const list=(error as{errors?:readonly unknown[]}).errors?.length?(error as{errors:readonly unknown[]}).errors:[error];
   for(const item of list){const position=(item as{position?:{line?:number;column?:number}}).position;add(file.path,position?.line??0,position?.column??0,String((item as Error).message));}
  }
 }
 return rows;
}

/** 📍️ Parses the live files of a known closure: where a capture itself cannot read a half-edited tree, this names the files that do not parse. A listed file that is gone (ENOENT, ENOTDIR) is a deletion of the tree and is skipped, never an empty file; any other read failure is named. */
/** 🧱️ The newest change (`mtime` or `ctime`, milliseconds) of any file of any module of a closure: a module is a member directory of a captured file plus its companion directories (`moduleCompanions`: schema, texts), so a promotion that captured the new code of a module while its schema or texts were still being written sees the module move, although the schema was no part of what moved first. Dot files are not counted; a directory that is gone counts as nothing.
 * @see ../🧬️schema/🔣️.json `moduleQuietMilliseconds` */
export function moduleNewestChangeV1(workspace:string,paths:readonly string[],policy:SealedPolicyV1=sealedPolicyV1):Readonly<{atMs:number;path:string}>{
 const root=resolve(workspace),modules=new Set<string>();
 for(const path of paths){const parts=path.split("/");parts.pop();if(policy.moduleCompanions.includes(parts.at(-1)??""))parts.pop();modules.add(parts.join("/"));}
 const directories=new Set<string>();for(const module of modules){directories.add(module);for(const companion of policy.moduleCompanions)directories.add(module===""?companion:module+"/"+companion);}
 let atMs=0,newest="";
 for(const directory of directories){
  let names:string[];try{names=readdirSync(join(root,...directory.split("/").filter(Boolean)));}catch{continue;}
  for(const name of names){
   if(name.startsWith("."))continue;
   try{const facts=statSync(join(root,...directory.split("/").filter(Boolean),name),{bigint:true});if(!facts.isFile())continue;const at=Number((facts.mtimeNs>facts.ctimeNs?facts.mtimeNs:facts.ctimeNs)/1000000n);if(at>atMs){atMs=at;newest=(directory===""?"":directory+"/")+name;}}catch{}
  }
 }
 return{atMs,path:newest};
}

/** 🧬️ Resolves every schema constant a sealed module reads against the schema file of the same snapshot: for `import schema from "./x.json"` each `schema.definitions.Name` (and `.const`) that code names must exist in that file, so a closure that holds the new code of a module with the old schema (or the reverse) is refused before it can become current instead of failing at its first use. Only schema files that the snapshot holds are checked.
 * @see ../🧬️schema/🔣️.json `schemaUnresolved` */
export function schemaRowsOfSnapshotV1(files:readonly Readonly<{path:string;base64:string}>[],policy:SealedPolicyV1=sealedPolicyV1):readonly SealedRowV1[]{
 const rows:SealedRowV1[]=[],byPath=new Map(files.map(file=>[file.path,file])),parsed=new Map<string,Record<string,unknown>|undefined>(),languages=sealedLanguagesV1(process.env,policy);
 const schemaOf=(path:string):Record<string,unknown>|undefined=>{
  if(parsed.has(path))return parsed.get(path);
  let value:Record<string,unknown>|undefined;try{const found=byPath.get(path);value=found===undefined?undefined:JSON.parse(Buffer.from(found.base64,"base64").toString("utf8")) as Record<string,unknown>;}catch{value=undefined;}
  parsed.set(path,value);return value;
 };
 for(const file of files){
  if(!/\.(?:ts|tsx|mts|mjs|js)$/u.test(file.path))continue;
  const text=Buffer.from(file.base64,"base64").toString("utf8");
  for(const imported of text.matchAll(/import\s+([A-Za-z_$][\w$]*)\s+from\s*["']([^"']+\.json)["']/gu)){
   const target=posix.normalize(posix.join(posix.dirname(file.path),imported[2]!)),schema=schemaOf(target);
   if(schema===undefined)continue;
   const definitions=(schema.definitions??{}) as Record<string,Record<string,unknown>|undefined>,name=imported[1]!.replace(/\$/gu,"\\$");
   for(const reference of text.matchAll(new RegExp(`(?<![\\w$.])${name}\\.definitions\\.([A-Za-z_$][\\w$]*)(\\.const)?`,"gu"))){
    const found=definitions[reference[1]!];
    if(found!==undefined&&(reference[2]===undefined||"const" in found))continue;
    if(rows.length>=policy.maximumBlockedRows)return rows;
    const before=text.slice(0,reference.index),line=before.split("\n").length;
    rows.push({path:file.path,line,column:before.length-before.lastIndexOf("\n"),message:sealedTextV1(languages,"schemaUnresolved",{reference:reference[0],schema:target},policy)});
   }
  }
 }
 return rows;
}
/** 🔗️ Refuses a candidate that imports a file nobody has: every relative import of the code of the snapshot must name a file of the snapshot or, for an asset the capture does not follow, a file of the live tree. The check is {@link unresolvedImportsOfSourceV1}, the one the snapshot cut uses, so a half-written peer edit (an importer without its imported schema or module) is refused by both before it can be sealed.
 * @see ../../📸️snapshot/🧱️module-cut/🟦️.ts */
export function unresolvedImportRowsOfSnapshotV1(workspace:string,files:readonly Readonly<{path:string;base64:string}>[],policy:SealedPolicyV1=sealedPolicyV1):readonly SealedRowV1[]{
 const root=resolve(workspace),held=new Set(files.map(file=>file.path)),languages=sealedLanguagesV1(process.env,policy),rows:SealedRowV1[]=[];
 const exists=(target:string)=>held.has(target)||existsSync(join(root,...target.split("/")));
 for(const file of files){
  if(!/\.(?:ts|tsx|mts|cts|mjs|js)$/u.test(file.path))continue;
  const text=Buffer.from(file.base64,"base64").toString("utf8");
  for(const spec of unresolvedImportsOfSourceV1(file.path,text,exists)){
   if(rows.length>=policy.maximumBlockedRows)return rows;
   const index=text.indexOf(spec),before=text.slice(0,Math.max(0,index));
   rows.push({path:file.path,line:before.split("\n").length,column:before.length-before.lastIndexOf("\n"),message:sealedTextV1(languages,"importUnresolved",{import:spec},policy)});
  }
 }
 return rows;
}
export function syntaxRowsOfPathsV1(workspace:string,paths:readonly string[],policy:SealedPolicyV1=sealedPolicyV1):readonly SealedRowV1[]{
 const files:{path:string;base64:string}[]=[];
 for(const path of paths){try{files.push({path,base64:readLiveFileV1(join(resolve(workspace),...path.split("/"))).toString("base64")});}catch(error){const code=(error as NodeJS.ErrnoException).code;if(code==="ENOENT"||code==="ENOTDIR")continue;files.push({path,base64:""});}}
 return syntaxRowsOfSnapshotV1(files,policy);
}

/** 🥾️ Boots a candidate in a loader child and lets its own entry answer the check argument: the entry imports everything it can run (door and every kernel), reports whether the loader it was started with is the loader it was built for and, when it is not, the loader text it needs. A skewed loader is repeated once under the candidate's own. Answers the first place the load failed. */
export async function loadCheckOfSnapshotV1(workspace:string,text:string,digest:string,loader:string,environment:Readonly<Record<string,string|undefined>>,policy:SealedPolicyV1,signal:AbortSignal,baselineMilliseconds:number|null=null):Promise<SealedLoadResultV1>{
 const started=Date.now(),host={load:loadavg()[0]??null,cores:availableParallelism()},budget=sealedLoadBudgetMillisecondsV1({baselineMilliseconds,...host},policy),commandBudget=sealedCommandBudgetMillisecondsV1(host,policy);let used=loader;
 for(let attempt=1;attempt<=2;attempt++){
  let ran=await runCanaryV1(workspace,text,digest,used,environment,policy,signal,budget),deadline=budget,tries=1;
  while(ran.unloaded===true&&tries<policy.check.loadAttempts&&!signal.aborted){deadline=Math.ceil(deadline*policy.check.loadRetryGrowthBasisPoints/10000);tries++;ran=await runCanaryV1(workspace,text,digest,used,environment,policy,signal,deadline);}
  if(!ran.ok)return{ok:false,rows:[rowOfLoadFailureV1(workspace,ran.output)],...ran.transient?{transient:true as const}:{},...ran.unloaded===true?{loadTimeout:{milliseconds:deadline,attempts:tries}}:{}};
  const answer=lastJsonV1(ran.output) as{check?:string;role?:string;matches?:boolean;loaderSha256?:string;loader?:string}|undefined;
  if(answer?.check!=="loaded")return{ok:false,rows:[rowOfLoadFailureV1(workspace,ran.output)]};
  if(answer.matches!==false){
   const failed=answer.role==="kernel"?undefined:(await Promise.all(policy.check.commands.map(command=>runSelfCheckV1(workspace,text,digest,used,command,environment,policy,signal,commandBudget)))).find(row=>row!==undefined);
   return failed?{ok:false,rows:[failed.row],...failed.transient?{transient:true as const}:{}}:{ok:true,milliseconds:Date.now()-started,...(used!==loader?{loader:used}:{})};
  }
  if(attempt===2||typeof answer.loader!=="string"||sealedHashV1(answer.loader)!==answer.loaderSha256)return{ok:false,rows:[{path:"(load)",line:0,column:0,message:sealedTextV1(sealedLanguagesV1(environment,policy),"candidateLoader",{},policy)}]};
  used=answer.loader;
 }
 return{ok:false,rows:[{path:"(load)",line:0,column:0,message:sealedTextV1(sealedLanguagesV1(environment,policy),"candidateNotLoaded",{},policy)}]};
}
/** 🧾️ The key of the verdict of a candidate's canary: the digest of the whole closure (identical bytes), the loader, the runtime version and platform, the digest of the canary's own code and the declared self-check commands. Identical key, identical verdict, so the candidate is not booted again. */
export function loadVerdictKeyV1(digest:string,loaderText:string,policy:SealedPolicyV1):string{return sealedHashV1(JSON.stringify([digest,sealedHashV1(loaderText),process.versions.bun??process.version,process.platform,process.arch,sealedHashV1([loadCheckOfSnapshotV1,runCanaryV1,runSelfCheckV1].map(item=>item.toString()).join("\n")),policy.check]));}
const verdictDirectoryV1=(entry:SealedEntryV1)=>join(dirname(entry.directory),"verdicts");
/** 🧾️ Whether a green verdict exists for the key (shared by every entry of the workspace). */
export const readLoadVerdictV1=(entry:SealedEntryV1,key:string):boolean=>existsSync(join(verdictDirectoryV1(entry),key+".json"));
/** 🧾️ Records a green verdict and keeps the newest `promotion.verdictKeep` records. */
export function writeLoadVerdictV1(entry:SealedEntryV1,key:string,milliseconds:number,policy:SealedPolicyV1):void{
 try{
  const directory=verdictDirectoryV1(entry);mkdirSync(directory,{recursive:true});writeSealedFileV1(join(directory,key+".json"),JSON.stringify({version:1,key,milliseconds,atMs:Date.now()}));
  const rows=readdirSync(directory).filter(name=>name.endsWith(".json")).map(name=>({name,at:statSync(join(directory,name)).mtimeMs})).sort((a,b)=>b.at-a.at);
  for(const row of rows.slice(policy.promotion.verdictKeep))rmSync(join(directory,row.name),{force:true});
 }catch{}
}
/** 🧼️ The environment of a candidate's canary and self-check children: a promotion runs without an invocation envelope, so the partition pin and door digest of the process that promotes name a reader of some other store (a captured run root has none) and would make the candidate door adopt a pin that cannot exist. */
export const promotionChildEnvironmentV1=(environment:Readonly<Record<string,string|undefined>>):Readonly<Record<string,string|undefined>>=>Object.fromEntries(Object.entries(environment).filter(([name])=>name!=="SEMIO_SEALED_PARTITION_PIN"&&name!==partitionRootVariableV1&&name!==partitionDigestVariableV1&&name!=="SEMIO_SEALED_DOOR_DIGEST"));
/** 🩺️ A failed self-check command: the place that failed and whether the failure says nothing about the candidate (the command did not end within its budget on a loaded host, was cancelled or was killed by a signal), so the promotion is retried instead of the tree being refused. */
type SealedSelfCheckV1=Readonly<{row:SealedRowV1;transient:boolean}>;
/** 🩺️ Runs one declared command line through the candidate's own front door (a light command: it needs no capacity and no graph) and answers the place that failed when it did not end with status 0: the candidate must be able to do something real, not only to load. */
function runSelfCheckV1(workspace:string,text:string,digest:string,loader:string,command:readonly string[],environment:Readonly<Record<string,string|undefined>>,policy:SealedPolicyV1,signal:AbortSignal,commandBudget:number):Promise<SealedSelfCheckV1|undefined>{
 return new Promise(accept=>{
  const child=spawn(process.execPath,capturedLoaderArgumentsV1(loader,[digest,"--semio-role=door",...command]),{cwd:workspace,env:{...promotionChildEnvironmentV1(environment),BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0",SEMIO_LANGUAGE:"en"} as NodeJS.ProcessEnv,stdio:["ignore","pipe","pipe","pipe","pipe"],windowsHide:true});
  let err="",settled=false;
  const finish=(row:SealedRowV1|undefined,transient=false)=>{if(settled)return;settled=true;clearTimeout(timer);signal.removeEventListener("abort",stop);accept(row===undefined?undefined:{row,transient});},stop=()=>{try{child.kill("SIGKILL");}catch{}finish({path:"(self-check)",line:0,column:0,message:"cancelled"},true);};
  const label=command.join(" "),timer=setTimeout(()=>{try{child.kill("SIGKILL");}catch{}finish({path:"(self-check)",line:0,column:0,message:sealedTextV1(sealedLanguagesV1(environment,policy),"selfCheckNotEnded",{command:label,milliseconds:commandBudget},policy)},true);},commandBudget);
  signal.addEventListener("abort",stop,{once:true});
  child.stdout!.resume();child.stderr!.on("data",(bytes:Buffer)=>{if(err.length<policy.check.maximumOutputBytes)err+=bytes.toString("utf8");});(child.stdio[4] as NodeJS.ReadableStream|null)?.resume();
  child.once("error",error=>finish({path:"(self-check)",line:0,column:0,message:String(error.message)}));
  child.once("close",(code,ended)=>finish(code===0?undefined:{...rowOfLoadFailureV1(workspace,err),message:sealedTextV1(sealedLanguagesV1(environment,policy),"selfCheckEnded",{command:label,code:String(code??ended),message:rowOfLoadFailureV1(workspace,err).message},policy).slice(0,300)},code===null));
  const pipe=child.stdio[3] as NodeJS.WritableStream|null;
  if(!pipe){stop();return;}
  pipe.on("error",()=>{});pipe.end(text,"utf8");
 });
}
const lastJsonV1=(output:string):unknown=>{for(const line of output.trim().split("\n").reverse()){try{return JSON.parse(line);}catch{}}return undefined;};
function runCanaryV1(workspace:string,text:string,digest:string,loader:string,environment:Readonly<Record<string,string|undefined>>,policy:SealedPolicyV1,signal:AbortSignal,budget:number):Promise<Readonly<{ok:boolean;output:string;transient?:true;unloaded?:true}>>{
 return new Promise(accept=>{
  const child=spawn(process.execPath,capturedLoaderArgumentsV1(loader,[digest,policy.check.argument+digest]),{cwd:workspace,env:{...promotionChildEnvironmentV1(environment),BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"} as NodeJS.ProcessEnv,stdio:["ignore","pipe","pipe","pipe"],windowsHide:true});
  let out="",err="",settled=false;
  const finish=(ok:boolean,output:string,transient=false,unloaded=false)=>{if(settled)return;settled=true;clearTimeout(timer);signal.removeEventListener("abort",stop);accept({ok,output,...transient?{transient:true as const}:{},...unloaded?{unloaded:true as const}:{}});},stop=()=>{try{child.kill("SIGKILL");}catch{}finish(false,"cancelled",true);};
  const timer=setTimeout(()=>{try{child.kill("SIGKILL");}catch{}finish(false,sealedTextV1(sealedLanguagesV1(environment,policy),"candidateNotLoadedWithin",{milliseconds:budget},policy),true,true);},budget);
  signal.addEventListener("abort",stop,{once:true});
  child.stdout!.on("data",(bytes:Buffer)=>{if(out.length<policy.check.maximumOutputBytes)out+=bytes.toString("utf8");});child.stderr!.on("data",(bytes:Buffer)=>{if(err.length<policy.check.maximumOutputBytes)err+=bytes.toString("utf8");});
  child.once("error",error=>finish(false,String(error.message)));
  child.once("close",(code,signal)=>{const printed=(err||out).trim();finish(code===0,code===0?out:printed||sealedTextV1(sealedLanguagesV1(environment,policy),"candidateEnded",{code:String(code),signal:String(signal)},policy),code!==0&&(signal!==null||printed===""),code!==0&&signal!==null&&printed==="");});
  const pipe=child.stdio[3] as NodeJS.WritableStream|null;
  if(!pipe){stop();return;}
  pipe.on("error",()=>{});pipe.end(text,"utf8");
 });
}
/** 🔎️ Finds the file and place a load failure names in the output of the child (the first `path:line:column` of a source file), else the first line of the message. */
/** 🧾️ Makes a refusal row storable whatever its text: whitespace collapses, `message` keeps the first line cut to the 300 characters of the record, and a text that did not fit (several languages, a long path) is kept whole, up to `maximumBlockedDetailCharacters`, as `detail`, so the reason is always recorded and printed.
 * @see ../🧬️schema/🔣️.json `Row` */
export function compactBlockedRowV1(row:SealedRowV1,policy:SealedPolicyV1=sealedPolicyV1):SealedRowV1{
 const whole=row.message.split("\n").map(line=>line.replace(/\s+/gu," ").trim()).filter(line=>line.length>0).join(" | ")||"-",first=(row.message.split("\n").map(line=>line.replace(/\s+/gu," ").trim()).find(line=>line.length>0)??"-").slice(0,300);
 const base={path:row.path.slice(0,1024)||"(unknown)",line:row.line,column:row.column,message:first};
 return whole===first?base:{...base,detail:whole.slice(0,policy.maximumBlockedDetailCharacters)};
}
export function rowOfLoadFailureV1(workspace:string,output:string):SealedRowV1{
 const place=/(\/[^\s():'"]+\.[cm]?[jt]sx?|[A-Za-z]:\\[^\s():'"]+\.[cm]?[jt]sx?):(\d+)(?::(\d+))?/u.exec(output),named=/module '(?:semio-source:)?([^']+\.[cm]?[jt]sx?)'/u.exec(output),lines=output.split("\n").map(line=>line.trim()).filter(line=>line.length>0),first=lines.find(line=>/^(?:error|[A-Za-z]*Error)\b/u.test(line))??lines[0]??"the candidate did not load";
 const message=first.replace(/\s+/gu," ").replace(/\.+$/u,"").slice(0,300);
 return place?{path:sealedRelativeV1(workspace,place[1]!),line:Number(place[2]),column:Number(place[3]??0),message}:{path:named?sealedRelativeV1(workspace,named[1]!):"(load)",line:0,column:0,message};
}

/** 🔒️ Holds the exclusive promotion lock of an entry while `body` runs: a SQLite exclusive transaction on the lock file, which the operating system releases when the process ends in any way (no heartbeat, no expiry, no takeover race). `undefined` when the lock was not obtained within the bound or `served()` said another process finished the work. */
export async function withPromotionLockV1<T>(entry:SealedEntryV1,options:Readonly<{policy:SealedPolicyV1;signal:AbortSignal;sleep:(milliseconds:number,signal:AbortSignal)=>Promise<void>;now:()=>number;step:(name:string)=>void|Promise<void>;served:()=>boolean;waiting:(pid:number|undefined,seconds:number)=>void;satisfied?:()=>boolean}>,body:()=>Promise<T>):Promise<T|undefined>{
 mkdirSync(entry.directory,{recursive:true});
 const database=new SqliteDatabaseV1(entry.lock),started=options.now();
 try{
  database.exec("PRAGMA busy_timeout="+options.policy.lock.busyTimeoutMilliseconds);
  for(;;){
   options.signal.throwIfAborted();await options.step("lock-attempt");
   try{database.exec("BEGIN EXCLUSIVE");break;}catch(error){
    if(!/lock|busy/iu.test(String((error as Error).message)))throw error;
    if(options.served()||options.satisfied?.()===true)return undefined;
    const waited=options.now()-started;
    if(waited>options.policy.lock.leaderMaximumMilliseconds||waited>options.policy.lock.waitMaximumMilliseconds&&!leaderLivesV1(entry,options.now(),options.policy))return undefined;
    options.waiting(holderPidV1(entry),Math.round((options.now()-started)/1000));
    await options.sleep(options.policy.lock.pollMilliseconds,options.signal);
   }
  }
  try{writeFileSync(join(entry.directory,"holder.json"),JSON.stringify({pid:process.pid,startedAtMs:options.now()}));}catch{}
  try{return await body();}finally{try{if(holderPidV1(entry)===process.pid)rmSync(join(entry.directory,"holder.json"),{force:true});}catch{}try{database.exec("ROLLBACK");}catch{}}
 }finally{try{database.close();}catch{}}
}
/** 👑️ Whether a leader is promoting this entry right now: the holder record names a live process and is younger than the longest a leader may take; a follower of such a leader keeps waiting for its result (and adopts it) instead of giving up after the short wait, which a promotion of minutes on a loaded host always outlasts. A record left by a process that ended is no leader. */
const leaderLivesV1=(entry:SealedEntryV1,now:number,policy:SealedPolicyV1):boolean=>{try{const value=JSON.parse(readFileSync(join(entry.directory,"holder.json"),"utf8")) as{pid?:unknown;startedAtMs?:unknown};return Number.isSafeInteger(value.pid)&&typeof value.startedAtMs==="number"&&now-value.startedAtMs<policy.lock.leaderMaximumMilliseconds&&processAliveV1(value.pid as number);}catch{return false;}};
/** 🛫️ Claims the one background promotion of an entry (single flight): the process that already runs it when a live one holds the claim (the caller joins it and runs what is promoted), else nothing after writing its own claim, which `pid` replaces once the promoter has started. The claim of an ended process or one older than the longest a leader may take is void.
 * @see ../🚦️trampoline/🟦️.ts who starts the promotion, ../🧪️tests/🛫️single-flight/🟦️.ts */
export function claimBackgroundPromotionV1(entry:SealedEntryV1,now:number,policy:SealedPolicyV1=sealedPolicyV1,pid=process.pid):number|undefined{
 mkdirSync(entry.directory,{recursive:true});const file=join(entry.directory,"background.json");
 for(let attempt=0;attempt<3;attempt++){
  try{writeFileSync(file,JSON.stringify({pid,atMs:now}),{flag:"wx"});return undefined;}catch(error){if((error as{code?:string}).code!=="EEXIST")return undefined;}
  try{const value=JSON.parse(readFileSync(file,"utf8")) as{pid?:unknown;atMs?:unknown};if(Number.isSafeInteger(value.pid)&&typeof value.atMs==="number"&&now-value.atMs<policy.lock.leaderMaximumMilliseconds&&processAliveV1(value.pid as number))return value.pid as number;}catch{}
  try{rmSync(file,{force:true});}catch{}
 }
 return undefined;
}
/** 🛫️ Names the process that runs the claimed background promotion. */
export function nameBackgroundPromotionV1(entry:SealedEntryV1,pid:number,now:number):void{try{writeFileSync(join(entry.directory,"background.json"),JSON.stringify({pid,atMs:now}));}catch{}}
/** 👑️ Whether a promotion is in flight for this entry (a live leader holds the lock). */
export const promotionLeaderLivesV1=(entry:SealedEntryV1,now:number,policy:SealedPolicyV1=sealedPolicyV1):boolean=>leaderLivesV1(entry,now,policy);
const holderPidV1=(entry:SealedEntryV1):number|undefined=>{try{const value=JSON.parse(readFileSync(join(entry.directory,"holder.json"),"utf8")) as{pid?:unknown};return Number.isSafeInteger(value.pid)?value.pid as number:undefined;}catch{return undefined;}};

/** 🎫️ Stages a lease for a candidate that waits for its commit: a file beside the snapshots naming the candidate, its loader and the snapshot it was staged against, owned by this process. The collection keeps what a live lease names; the lease expires with the process (a dead owner) or after `stageLeaseMilliseconds`, whichever comes first. */
export function leaseStagedSealedV1(entry:SealedEntryV1,digest:string,loader:string,basedOn:string|null,now:number,pid=process.pid):void{
 writeSealedFileV1(join(entry.directory,digest+"."+pid+".stage.json"),JSON.stringify({version:1,digest,loader,basedOn,pid,atMs:now}));
}
/** 🎫️ Releases this process's lease of a candidate: it was committed or rolled back. */
export function releaseStagedSealedV1(entry:SealedEntryV1,digest:string,pid=process.pid):void{rmSync(join(entry.directory,digest+"."+pid+".stage.json"),{force:true});}
/** 🎫️ Leases what a group under assembly references (snapshot, receipt, loader of the pointer): the collection and the rollback of a peer keep a leased digest, so a peer's promotion or cleanup can no longer take the receipt away from a group that is still being assembled. Returns the release. */
export function leaseGroupPointerV1(entry:SealedEntryV1,pointer:SealedPointerV1,now:number):()=>void{leaseStagedSealedV1(entry,pointer.digest,pointer.loader,null,now);return()=>releaseStagedSealedV1(entry,pointer.digest);}
/** 🛠️ Writes the receipt of a pointer again from its own intact snapshot and loader when the receipt is gone or holds no tree: the files carry the digests of the snapshot and the stale stamp (so the drift check hashes them), no listing is claimed. `true` when a receipt was written; `false` when it was fine or the snapshot is gone too (a restage is then the only way). */
export function rebuildSealedReceiptV1(entry:SealedEntryV1,pointer:SealedPointerV1,now:number):boolean{
 const existing=readSealedReceiptV1(entry,pointer.digest);
 if(existing!==undefined&&existing.tree!==null&&existing.loader===pointer.loader)return false;
 const text=readSealedSnapshotV1(entry,pointer);if(text===undefined||readSealedLoaderV1(entry,pointer)===undefined)return false;
 let files:readonly{path:string;sha256:string}[];try{files=JSON.parse(text).files;}catch{return false;}
 const receipt:SealedReceiptV1={version:1,entry:entry.entry,digest:pointer.digest,loader:pointer.loader,createdAtMs:now,changes:{previous:null,added:0,removed:0,changed:0,paths:[]},validation:{syntaxFiles:0,syntaxMilliseconds:0,loadMilliseconds:null},tree:{files:files.map(file=>[file.path,file.sha256,sealedStaleStampV1] as const),directories:[],listings:[],absent:[]}};
 writeSealedFileV1(entry.receipt(pointer.digest),JSON.stringify(receipt));return true;
}
const processAliveV1=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return(error as{code?:string}).code==="EPERM";}};
/** 🛡️ What the live leases of one entry directory protect from the collection (candidate and base digests, loaders). A lease whose owner died or that outlived `stageLeaseMilliseconds` protects nothing and is removed. */
export function liveStageLeasesV1(directory:string,now:number,policy:SealedPolicyV1=sealedPolicyV1):Readonly<{digests:ReadonlySet<string>;loaders:ReadonlySet<string>}>{
 const digests=new Set<string>(),loaders=new Set<string>();let names:string[];try{names=readdirSync(directory);}catch{return{digests,loaders};}
 for(const name of names){
  if(!/^[0-9a-f]{64}\.\d+\.stage\.json$/u.test(name))continue;
  const file=join(directory,name);let lease:{digest?:unknown;loader?:unknown;basedOn?:unknown;pid?:unknown;atMs?:unknown}|undefined;
  try{lease=JSON.parse(readFileSync(file,"utf8"));}catch{}
  const live=lease!==undefined&&Number.isSafeInteger(lease.pid)&&typeof lease.atMs==="number"&&now-lease.atMs<policy.stageLeaseMilliseconds&&processAliveV1(lease.pid as number);
  if(!live){try{rmSync(file,{force:true});}catch{}continue;}
  for(const value of[lease!.digest,lease!.basedOn])if(typeof value==="string"&&/^[0-9a-f]{64}$/u.test(value))digests.add(value);
  if(typeof lease!.loader==="string"&&/^[0-9a-f]{64}$/u.test(lease!.loader))loaders.add(lease!.loader);
 }
 return{digests,loaders};
}

/** 🧹️ Removes what no pointer needs any more from one entry: every snapshot and receipt that is neither current nor one of the kept previous ones, once it has been quiet for the declared time; then, over the whole store, the oldest unprotected snapshots until the store fits its budget. */
export function collectSealedStoreV1(workspace:string,entry:SealedEntryV1,pointer:SealedPointerV1,now:number,policy:SealedPolicyV1=sealedPolicyV1):Readonly<{removed:number;bytes:number}>{
 try{return withPartitionRootsV1(workspace,policy,roots=>{
 const leased=liveStageLeasesV1(entry.directory,now,policy),keep=new Set([pointer.digest,...pointer.previous,...leased.digests,...roots.filter(row=>row.entry===entry.entry).map(row=>row.digest)]);let removed=0,bytes=0;
 const sweep=(directory:string,protectedDigests:ReadonlySet<string>,age:number,budget?:{over:number})=>{
  let names:string[];try{names=readdirSync(directory);}catch{return;}
  const rows:{path:string;size:number;at:number}[]=[];
  for(const name of names){const match=/^([0-9a-f]{64})\.(?:seal\.)?json$/u.exec(name);if(!match||protectedDigests.has(match[1]!))continue;try{const facts=statSync(join(directory,name));rows.push({path:join(directory,name),size:facts.size,at:facts.mtimeMs});}catch{}}
  rows.sort((a,b)=>a.at-b.at);
  for(const row of rows){if(budget?budget.over<=0:now-row.at<age)continue;try{rmSync(row.path,{force:true});removed++;bytes+=row.size;if(budget)budget.over-=row.size;}catch{}}
 };
 sweep(entry.directory,keep,policy.quietMilliseconds);
 const loaders=new Set([...leased.loaders,...[...keep].flatMap(digest=>{const receipt=readSealedReceiptV1(entry,digest);return receipt?[receipt.loader]:[];}),...roots.filter(row=>row.entry===entry.entry).map(row=>row.loader)]);
 try{for(const name of readdirSync(entry.directory)){const match=/^([0-9a-f]{64})\.loader\.js$/u.exec(name);if(!match||loaders.has(match[1]!))continue;const file=join(entry.directory,name);try{if(now-statSync(file).mtimeMs>=policy.quietMilliseconds){rmSync(file,{force:true});removed++;}}catch{}}}catch{}
 const store=join(resolve(workspace),...policy.cacheDirectory.split("/"));let total=0;const owners:{directory:string;keep:Set<string>}[]=[];
 try{for(const name of readdirSync(store)){const directory=join(store,name);let current:SealedPointerV1|undefined;try{current=sealedPointerOfV1(JSON.parse(readFileSync(join(directory,"current.json"),"utf8")));}catch{}try{for(const file of readdirSync(directory))total+=statSync(join(directory,file)).size;}catch{continue;}const protectedRoots=roots.filter(row=>sealedEntryOfV1(workspace,row.entry,policy).directory===directory).map(row=>row.digest);owners.push({directory,keep:new Set([...(current?[current.digest,...current.previous]:[]),...liveStageLeasesV1(directory,now,policy).digests,...protectedRoots])});}}catch{}
 if(total>policy.maximumBytes){const budget={over:total-policy.maximumBytes};for(const owner of owners)if(budget.over>0)sweep(owner.directory,owner.keep,0,budget);}
 return Object.freeze({removed,bytes});});}catch(error){const code=(error as{code?:string;errcode?:number}).code,n=(error as{errcode?:number}).errcode;if(code==="SQLITE_BUSY"||code==="SQLITE_LOCKED"||n!==undefined&&[5,6].includes(n&255))return Object.freeze({removed:0,bytes:0});throw error;}
}

/** 📝️ The promotion record of an entry: one JSON line per promotion with what changed and what was tested against the candidate. */
export const sealedPromotionRecordPathV1=(entry:SealedEntryV1):string=>join(entry.directory,"promotions.jsonl");
const eventLog=sealedPromotionRecordPathV1;
/** 🥀️ The stamp of a file whose live bytes moved away from the bytes a generation captured: it equals no stat stamp, so the drift check hashes the file and finds the difference. */
export const sealedStaleStampV1="stale";
function mismatchedV1(workspace:string,tree:SealedTreeV1,candidate:SealedCandidateV1["snapshot"],sinceMs:number):readonly string[]{
 const root=resolve(workspace),wanted=new Map(candidate.files.map(file=>[file.path,file.sha256])),moved:string[]=[];
 for(const[path] of tree.files){
  const expected=wanted.get(path);if(expected===undefined)continue;
  try{const facts=statSync(join(root,...path.split("/")),{bigint:true}),at=Number((facts.mtimeNs>facts.ctimeNs?facts.mtimeNs:facts.ctimeNs)/1000000n);if(at>=sinceMs-1000&&sealedHashV1(readLiveFileV1(join(root,...path.split("/"))))!==expected)moved.push(path);}catch{moved.push(path);}
 }
 return moved;
}
/** 🧬️ Tells whether a stored snapshot still holds the bytes its name promises, so a snapshot that was damaged after its promotion is written again by the next promotion instead of being trusted for ever. */
function snapshotIntactV1(path:string,digest:string):boolean{try{return sealedHashV1(readFileSync(path,"utf8"))===digest;}catch{return false;}}

/** 🏛️ Resolves the snapshot one command runs from. A fresh stored snapshot is used as it is (a stat fingerprint, no file read). A drifted tree is promoted under the entry lock: re-check after the lock (a peer may have promoted it), refuse a tree already known to be blocked, capture until the tree holds still, parse every file, boot the candidate, publish snapshot, receipt and pointer in that order, collect. Anything that fails keeps the current pointer, prints in both languages which place blocks the promotion and runs the last good snapshot; without one, the failure is the refusal. */
export async function resolveSealedImplementationV1(workspace:string,entry:SealedEntryV1,dependencies:SealedDepsV1):Promise<SealedResolutionV1>{
 const policy=dependencies.policy??sealedPolicyV1,environment=dependencies.environment??process.env,languages=sealedLanguagesV1(environment,policy),signal=dependencies.signal??never,now=dependencies.now??Date.now,sleep=dependencies.sleep??naps,step=dependencies.step??(()=>{}),notices:string[]=[];
 const say=(key:string,values:Readonly<Record<string,string|number>>={})=>{const line=sealedTextV1(languages,key,values,policy);notices.push(line);dependencies.write?.(line+"\n");},shortDigest=(digest:string)=>digest.slice(0,12);
 const usable=():{pointer:SealedPointerV1;text:string;loader:string;receipt:SealedReceiptV1|undefined}|undefined=>{const pointer=readSealedPointerV1(entry);if(!pointer)return undefined;const text=readSealedSnapshotV1(entry,pointer),loader=readSealedLoaderV1(entry,pointer);return text===undefined||loader===undefined?undefined:{pointer,text,loader,receipt:readSealedReceiptV1(entry,pointer.digest)};};
 const fresh=(value:{receipt:SealedReceiptV1|undefined}|undefined)=>value?.receipt?.tree?sealedTreeDriftV1(workspace,value.receipt.tree):undefined;
 const result=(status:SealedStatusV1,value:{pointer:SealedPointerV1;text:string;loader:string},rows:readonly SealedRowV1[]=[],captures=0):SealedResolutionV1=>Object.freeze({status,pointer:value.pointer,text:value.text,loader:value.loader,rows,captures,notices});
 const rowsText=(rows:readonly SealedRowV1[])=>[...rows.slice(0,policy.shownBlockedRows).map(row=>sealedTextV1(["en"],"blockedRow",{path:row.path,line:row.line,column:row.column,message:row.detail??row.message},policy)),...(rows.length>policy.shownBlockedRows?[sealedTextV1(languages.slice(0,1),"blockedMore",{count:rows.length-policy.shownBlockedRows},policy)]:[])].join("; ");
 const refusedOrBehind=(blocked:readonly SealedRowV1[],captures:number,status:SealedStatusV1,current:ReturnType<typeof usable>)=>{
  if(!current){throw Object.assign(Error(sealedTextV1(languages,"none",{rows:rowsText(blocked),variable:policy.modeVariable},policy)),{code:"SEMIO_IMPLEMENTATION_NONE",rows:blocked});}
  say("blocked",{rows:rowsText(blocked),digest:shortDigest(current.pointer.digest),promoted:new Date(current.pointer.promotedAtMs).toTimeString().slice(0,8),variable:policy.modeVariable});
  return result(status,current,blocked,captures);
 };
 await step("start");signal.throwIfAborted();
 await step("read-current");let current=usable();
 await step("drift-check");let drift=fresh(current);
 if(current&&drift?.fresh)return result("fresh",current);
 const holds=(record:SealedBlockedV1)=>record.transient?false:record.tree?sealedTreeDriftV1(workspace,record.tree).fresh:now()-record.atMs<policy.blockedRetryMilliseconds,known=readSealedBlockedV1(entry);
 if(known&&holds(known))return refusedOrBehind(known.rows,0,"blocked",current);
 let captures=0;const seen=current?.pointer.digest;
 const served=()=>{const value=usable();return value!==undefined&&value.pointer.digest!==seen&&(dependencies.current!==true||fresh(value)?.fresh===true);};
 const outcome=await withPromotionLockV1<SealedResolutionV1>(entry,{policy,signal,sleep,now,step,served,waiting:(pid,seconds)=>{if(seconds===0||seconds%10===0)say("waiting",{pid:pid??0,seconds,limit:Math.round(policy.lock.leaderMaximumMilliseconds/1000)});},satisfied:()=>{if(dependencies.current===true||current===undefined||now()-current.pointer.promotedAtMs>=policy.promotion.agedMilliseconds)return false;say("joined",{digest:shortDigest(current.pointer.digest),pid:holderPidV1(entry)??0});return true;}},async()=>{
  await step("reread");
  current=usable();drift=fresh(current);
  if(current&&drift?.fresh)return result("served",current);
  const blockedNow=readSealedBlockedV1(entry);
  if(blockedNow&&holds(blockedNow))return refusedOrBehind(blockedNow.rows,captures,"blocked",current);
  const started=now();say("promoting",{entry:sealedRelativeV1(workspace,entry.entry).split("/").slice(-2).join("/")});
  const block=async(rows:readonly SealedRowV1[],tree:SealedTreeV1|null,transient=false)=>{const record:SealedBlockedV1={version:1,entry:entry.entry,atMs:now(),rows:rows.slice(0,policy.maximumBlockedRows).map(row=>compactBlockedRowV1(row,policy)),tree,transient};if(!sealedBlockedOfV1(record))throw Error(sealedTextV1(sealedLanguagesV1(environment,policy),"blockedRecordInvalid",{},policy));writeSealedFileV1(entry.blocked,JSON.stringify(record));return refusedOrBehind(rows,captures,"blocked",current);};
  await step("capture");
  let candidate:SealedCandidateV1|undefined,tree:SealedTreeV1|null=null,text="",digest="",stable=false,moving:readonly string[]=[];
  for(let attempt=1;attempt<=policy.captureAttempts&&!stable;attempt++){
   signal.throwIfAborted();const begun=now();
   try{candidate=await dependencies.capture(signal);}catch(error){if(signal.aborted)throw error;const vanished=/\b(ENOENT|ENOTDIR)\b/u.test(String((error as NodeJS.ErrnoException).code??"")+" "+String((error as Error).message??error));if(vanished&&attempt<policy.captureAttempts){await sleep(policy.settleMilliseconds,signal);continue;}const swept=current?.receipt?.tree?syntaxRowsOfPathsV1(workspace,current.receipt.tree.files.map(row=>row[0]),policy):[];return block(swept.length?swept:[{path:"(capture)",line:0,column:0,message:String((error as Error).message??error).replace(/\s+/gu," ").slice(0,300)}],swept.length&&current?.receipt?.tree?sealedRestampV1(workspace,current.receipt.tree):null,vanished);}
   captures++;
   text=JSON.stringify(candidate.snapshot);digest=sealedHashV1(text);
   tree=sealedTreeOfCaptureV1(workspace,candidate.snapshot.files,candidate.structure,policy)??null;
   if(!tree){stable=true;break;}
   if(dependencies.generation===true&&dependencies.generationStartedMs!==undefined){const stale=new Set(mismatchedV1(workspace,tree,candidate.snapshot,dependencies.generationStartedMs));if(stale.size>0)tree=Object.freeze({...tree,files:tree.files.map(row=>stale.has(row[0])?[row[0],row[1],sealedStaleStampV1] as const:row)});}
   const changed=dependencies.generation===true?[]:mismatchedV1(workspace,tree,candidate.snapshot,begun);moving=[...changed,...emptyJsonPathsV1(candidate.snapshot.files)];
   const quietFor=dependencies.generation===true?policy.settleMilliseconds:now()-sealedNewestChangeV1(workspace,tree),module=moduleNewestChangeV1(workspace,candidate.snapshot.files.map(file=>file.path),policy),moduleQuiet=now()-module.atMs,moduleMoving=moduleQuiet<policy.moduleQuietMilliseconds;
   if(moduleMoving)moving=[...moving,module.path];
   if(moving.length===0&&quietFor>=policy.settleMilliseconds){stable=true;break;}
   if(changed.length===0&&!moduleMoving&&attempt===policy.captureAttempts){stable=true;break;}
   await sleep(Math.max(1,moduleMoving?Math.min(policy.moduleQuietMilliseconds-moduleQuiet,policy.moduleQuietMilliseconds):moving.length===0?policy.settleMilliseconds-quietFor:policy.settleMilliseconds),signal);
  }
  if(!stable||!candidate){const files=moving.slice(0,policy.shownBlockedRows).join(", ")||"-";if(!current)return block([{path:moving[0]??"(capture)",line:0,column:0,message:"the tree kept changing while it was captured"}],null);say("unstable",{files,digest:shortDigest(current.pointer.digest)});return result("unstable",current,[],captures);}
  const same=current?.pointer.digest===digest,receiptOfDigest=readSealedReceiptV1(entry,digest),stored=receiptOfDigest!==undefined&&existsSync(entry.loader(receiptOfDigest.loader))&&snapshotIntactV1(entry.snapshot(digest),digest);
  let loaderText=dependencies.loader??"";
  let syntaxMilliseconds=receiptOfDigest?.validation.syntaxMilliseconds??0,syntaxFiles=receiptOfDigest?.validation.syntaxFiles??0,loadMilliseconds:number|null=receiptOfDigest?.validation.loadMilliseconds??null;
  if(!same&&!stored){
   await step("validate");
   const parsed=now(),rows=syntaxRowsOfSnapshotV1(candidate.snapshot.files,policy);syntaxMilliseconds=now()-parsed;syntaxFiles=candidate.snapshot.files.length;
   if(rows.length)return block(rows,tree);
   const unresolved=[...unresolvedImportRowsOfSnapshotV1(workspace,candidate.snapshot.files,policy),...schemaRowsOfSnapshotV1(candidate.snapshot.files,policy)];
   if(unresolved.length)return block(unresolved,tree,true);
   if(dependencies.loader!==undefined||dependencies.load!==undefined){await step("load");const verdictKey=loadVerdictKeyV1(digest,dependencies.loader??"",policy),known=readLoadVerdictV1(entry,verdictKey),loaded=known?{ok:true as const,milliseconds:0}:await(dependencies.load?.(text,digest,signal)??loadCheckOfSnapshotV1(workspace,text,digest,dependencies.loader!,environment,policy,signal,current?.receipt?.validation.loadMilliseconds??null));if(!loaded.ok){if(loaded.loadTimeout!==undefined&&current){say("loadTimeout",{milliseconds:loaded.loadTimeout.milliseconds,attempts:loaded.loadTimeout.attempts,digest:shortDigest(current.pointer.digest)});return result("load-timeout",current,[],captures);}return block(loaded.rows,tree,loaded.transient===true);}if(!known&&loaded.loader===undefined)writeLoadVerdictV1(entry,verdictKey,loaded.milliseconds,policy);loadMilliseconds=loaded.milliseconds;loaderText=loaded.loader??loaderText;}
  }
  await step("publish-snapshot");
  const loaderDigest=stored&&receiptOfDigest?receiptOfDigest.loader:sealedHashV1(loaderText);
  if(dependencies.stage&&!same)leaseStagedSealedV1(entry,digest,loaderDigest,current?.pointer.digest??null,now());
  if(!existsSync(entry.loader(loaderDigest)))writeSealedFileV1(entry.loader(loaderDigest),loaderText,0o444);
  loaderText=readFileSync(entry.loader(loaderDigest),"utf8");
  if(!stored&&!same)writeSealedFileV1(entry.snapshot(digest),text,0o444);
  const previousReceipt=current?.receipt,changes=sealedChangesV1(previousReceipt?.tree&&current?{digest:current.pointer.digest,files:previousReceipt.tree.files.map(row=>[row[0],row[1]] as const)}:current?{digest:current.pointer.digest,files:[]}:undefined,(tree?tree.files.map(row=>[row[0],row[1]] as const):candidate.snapshot.files.map(file=>[file.path,file.sha256] as const))),receipt:SealedReceiptV1=receiptOfDigest&&same?{...receiptOfDigest,tree}:{version:1,entry:entry.entry,digest,loader:loaderDigest,createdAtMs:now(),changes:same&&receiptOfDigest?receiptOfDigest.changes:changes,validation:{syntaxFiles,syntaxMilliseconds,loadMilliseconds},tree};
  writeSealedFileV1(entry.receipt(digest),JSON.stringify(receipt));
  await step("publish-pointer");
  const pointer:SealedPointerV1={version:1,entry:entry.entry,digest,loader:loaderDigest,bytes:Buffer.byteLength(text),files:candidate.snapshot.files.length,promotedAtMs:same&&current?current.pointer.promotedAtMs:now(),previous:same&&current?current.pointer.previous:[...(current&&current.pointer.digest!==digest?[current.pointer.digest]:[]),...(current?.pointer.previous??[])].filter((value,index,list)=>value!==digest&&list.indexOf(value)===index).slice(0,policy.keepPrevious)};
  if(dependencies.stage&&!same)return Object.freeze({status:"staged" as const,pointer,text,loader:loaderText,rows:[],captures,notices,basedOn:current?.pointer.digest??null,changes:receipt.changes});
  writeSealedFileV1(entry.pointer,JSON.stringify(pointer));
  if(!same)try{appendFileSync(eventLog(entry),JSON.stringify({atMs:now(),digest,pid:dependencies.pid??process.pid,...receipt.changes})+"\n");}catch{}
  rmSync(entry.blocked,{force:true});
  await step("gc");
  collectSealedStoreV1(workspace,entry,pointer,now(),policy);
  if(!same)say("promoted",{digest:shortDigest(digest),entry:sealedRelativeV1(workspace,entry.entry).split("/").slice(-2).join("/"),files:pointer.files,seconds:Math.round((now()-started)/100)/10});
  return Object.freeze({status:same?"refreshed":"promoted",pointer,text,loader:loaderText,rows:[],captures,notices});
 });
 await step("unlock");
 if(outcome)return outcome;
 const settled=usable();
 if(settled&&(fresh(settled)?.fresh||settled.pointer.digest!==seen&&dependencies.current!==true))return result("served",settled);
 if(settled)return result("busy",settled);
 throw Object.assign(Error(sealedTextV1(languages,"none",{rows:"-",variable:policy.modeVariable},policy)),{code:"SEMIO_IMPLEMENTATION_NONE",rows:[]});
}

/** 🧪️ Moves the pointer of a staged candidate: under the lock of the entry, only while the pointer still names the snapshot the candidate was staged against (a peer that promoted meanwhile wins: `moved`) and the staged snapshot and loader are still stored (`unstaged` when they are gone, a reason of its own: the staging lease keeps the collection away from them); then pointer, promotion record (with what was tested), the cleared block and the collection, as an ordinary promotion does. The pointer rename is the commit point.
 * @see ../✅️verification/🟦️.ts */
export async function commitStagedSealedV1(workspace:string,entry:SealedEntryV1,staged:SealedResolutionV1,dependencies:Pick<SealedDepsV1,"policy"|"environment"|"signal"|"now"|"sleep"|"write"|"step"|"pid">&Readonly<{tested?:Readonly<Record<string,unknown>>|null}>={}):Promise<SealedResolutionV1>{
 const policy=dependencies.policy??sealedPolicyV1,environment=dependencies.environment??process.env,languages=sealedLanguagesV1(environment,policy),signal=dependencies.signal??never,now=dependencies.now??Date.now,step=dependencies.step??(()=>{});
 const outcome=await withPromotionLockV1<SealedResolutionV1>(entry,{policy,signal,sleep:dependencies.sleep??naps,now,step,served:()=>false,waiting:()=>{}},async()=>{
  const current=readSealedPointerV1(entry),loaderStored=existsSync(entry.loader(staged.pointer.loader)),snapshotStored=snapshotIntactV1(entry.snapshot(staged.pointer.digest),staged.pointer.digest);
  if(!loaderStored||!snapshotStored)return Object.freeze({...staged,status:"unstaged" as const});
  let pointer:SealedPointerV1={...staged.pointer,promotedAtMs:now()};
  if((current?.digest??null)!==(staged.basedOn??null)){
   const treeOf=(digest:string)=>readSealedReceiptV1(entry,digest)?.tree?.files.map(row=>[row[0],row[1]] as const),tested=treeOf(staged.pointer.digest),named=current?treeOf(current.digest):undefined,base=staged.basedOn?treeOf(staged.basedOn):undefined;
   const candidateAtMs=readSealedReceiptV1(entry,staged.pointer.digest)?.createdAtMs,currentAtMs=current?(readSealedReceiptV1(entry,current.digest)?.createdAtMs??current.promotedAtMs):undefined;
   const peer=tested!==undefined&&named!==undefined&&base!==undefined?sealedPeerChangesV1(base,named,tested):undefined;
   const action=sealedMovedActionV1({currentDigest:current?.digest??null,stagedDigest:staged.pointer.digest,treesEqual:tested!==undefined&&named!==undefined&&sealedTreesEqualV1(tested,named),...peer===undefined?{}:{peer},...candidateAtMs===undefined||currentAtMs===undefined?{}:{candidateAtMs,currentAtMs}});
   if(action==="refuse"){
    const reason=sealedMovedRefusalV1({currentDigest:current?.digest??null,...peer===undefined?{}:{peer}}),paths=peer?.intersecting??[];
    dependencies.write?.(sealedTextV1(languages,"movedRefused",{digest:staged.pointer.digest.slice(0,12),reason,count:paths.length,path:paths[0]??"-"},policy)+"\n");
    return Object.freeze({...staged,status:"moved" as const,moved:Object.freeze({reason,paths:Object.freeze(paths.slice(0,20))})});
   }
   if(action==="already")return Object.freeze({...staged,pointer:current!,status:"promoted" as const});
   if(action==="adopt"){dependencies.write?.(sealedTextV1(languages,"adopted",{digest:staged.pointer.digest.slice(0,12),current:current!.digest.slice(0,12)},policy)+"\n");return Object.freeze({...staged,pointer:current!,status:"promoted" as const});}
   if(action==="supersede")dependencies.write?.(sealedTextV1(languages,"superseded",{digest:staged.pointer.digest.slice(0,12),current:current!.digest.slice(0,12)},policy)+"\n");
   if(action==="rebase")dependencies.write?.(sealedTextV1(languages,"rebased",{digest:staged.pointer.digest.slice(0,12),subsumed:peer!.subsumed,outside:peer!.outside},policy)+"\n");
   pointer={...pointer,previous:[current!.digest,...current!.previous].filter((value,index,list)=>value!==pointer.digest&&list.indexOf(value)===index).slice(0,policy.keepPrevious)};
  }
  await step("publish-pointer");
  writeSealedFileV1(entry.pointer,JSON.stringify(pointer));
  try{appendFileSync(eventLog(entry),JSON.stringify({atMs:now(),digest:pointer.digest,pid:dependencies.pid??process.pid,...(staged.changes??{}),tested:dependencies.tested??null})+"\n");}catch{}
  rmSync(entry.blocked,{force:true});
  await step("gc");
  collectSealedStoreV1(workspace,entry,pointer,now(),policy);
  const line=sealedTextV1(languages,"promoted",{digest:pointer.digest.slice(0,12),entry:sealedRelativeV1(workspace,entry.entry).split("/").slice(-2).join("/"),files:pointer.files,seconds:0},policy);
  dependencies.write?.(line+"\n");
  return Object.freeze({...staged,status:"promoted" as const,pointer,notices:[...staged.notices,line]});
 });
 if(outcome?.status==="promoted"||outcome?.status==="unstaged")releaseStagedSealedV1(entry,staged.pointer.digest);
 return outcome??Object.freeze({...staged,status:"no-lock" as const});
}

/** 🧹️ Rolls a staged candidate back: releases its lease and removes its snapshot and receipt unless the pointer, a kept previous snapshot or the live lease of another promoter names the same digest (snapshots are content-addressed, so two promoters of one tree share one file: the one that rolls back must not take the receipt away from the one that still tests it; a candidate nobody committed is never referenced, so nothing else changes); the pointer is untouched. The loader text is content-addressed and left to the collection. */
export function discardStagedSealedV1(entry:SealedEntryV1,staged:SealedResolutionV1):boolean{
 const current=readSealedPointerV1(entry);releaseStagedSealedV1(entry,staged.pointer.digest);
 if(current&&(current.digest===staged.pointer.digest||current.previous.includes(staged.pointer.digest)))return false;
 if(liveStageLeasesV1(entry.directory,Date.now()).digests.has(staged.pointer.digest))return false;
 rmSync(entry.snapshot(staged.pointer.digest),{force:true});rmSync(entry.receipt(staged.pointer.digest),{force:true});return true;
}

/** ↩️ Puts a pointer back to the one it was before a promotion moved it: the automatic rollback of a promotion whose later step failed. `undefined` removes the pointer a first promotion wrote. */
export function restoreSealedPointerV1(entry:SealedEntryV1,previous:SealedPointerV1|undefined):void{
 if(previous===undefined)rmSync(entry.pointer,{force:true});else writeSealedFileV1(entry.pointer,JSON.stringify(previous));
}
