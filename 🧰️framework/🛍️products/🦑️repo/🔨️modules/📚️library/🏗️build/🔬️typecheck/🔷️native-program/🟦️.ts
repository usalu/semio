import {spawn} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {basename,dirname,isAbsolute,join,relative,resolve} from "node:path";
import texts from "./📖️texts/🔣️.json" with {type:"json"};
import {bindCatalogV1,textV1,type TextValuesV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {errorTextsV1,repoErrorV1,type RepoErrorCodeV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {writeDiagnosticLineV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import {terminateOwnedChildTree} from "../../../../../../../🔨️modules/🏃️process/🪓️termination/🟦️.ts";
import policy from "./🔣️.json" with {type:"json"};
import {typecheckHeapMegabytesV1} from "../🧠️heap/🟦️.ts";
import {typecheckCompilerFilesV1,typecheckSplitFileListV1,type TypecheckCompileV1} from "../🟦️.ts";
import {parseTypecheckConfigurationV1} from "../🔏️configuration/🟦️.ts";
import {importClosureOfFileV1,VERDICT_REUSE_POLICY_V1} from "../../🔁️verdict-reuse/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../🌡️host-capacity/🎛️control/🟦️.ts";
import {hostCapacityDirectoryV1,learnableHostRunV1,newHostCapacityIdV1,readHostEstimateStoreV1,recordHostOutcomeV1,requireHostCapacityV1,updateHostEstimateStoreV1,withHostCapacityV1,type HostRequestV1,type HostRunV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";
import {estimateHostRatioV1,hostOutgrownFixedMegabytesV1,rampHostRequestV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🟦️.ts";
import {hostRunRoomMegabytesV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {hostProfileV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪞️profile/🟦️.ts";
import {USED_RECORD_ENVIRONMENT_V1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📋️used-record/🟦️.ts";

/** 📜️ The policy of the native compiler program: where it is, which version and bytes are admitted, how a run is split and what it books. */
export type TypecheckNativePolicyV1=typeof policy;

/** 🧭️ The absolute path of the compiler program of one platform and architecture. */
export function typecheckNativeProgramV1(root:string,limits:TypecheckNativePolicyV1=policy,platform:string=process.platform,architecture:string=process.arch):string{
 const {package:folder,executable}=limits.program;
 return resolve(root,folder.replace("{platform}",platform).replace("{architecture}",architecture),(executable as Readonly<Record<string,string>>)[platform]??executable.default);
}

/** 🗂️ The texts of this module in English and German. */
export const TYPECHECK_NATIVE_TEXTS_V1=bindCatalogV1("typecheck-native",texts);

/** 🚨️ One refusal as an error whose message reads in both languages (the caller wraps a failed compile into its own refusal and keeps the message); the typed refusal is its cause. */
const refused=(code:RepoErrorCodeV1,key:keyof typeof texts.messages,values:TextValuesV1):Error=>{const cause=repoErrorV1(TYPECHECK_NATIVE_TEXTS_V1,code,key,values);return new Error(errorTextsV1(cause),{cause});};

/** 🔏️ Refuses a program that is not the pinned one: none, another package version, or other bytes. Only darwin-arm64 has a pinned SHA-256; the Linux and Windows programs are pinned by their version here and their package digest in the lock file. */
export function verifyTypecheckNativeProgramV1(root:string,path:string,limits:TypecheckNativePolicyV1=policy,host:string=process.platform+"-"+process.arch):void{
 const {version,distributions}=limits.program,program=relative(root,path);
 if(!existsSync(path))throw refused("missing","compiler.missing",{program,version});
 const found=(JSON.parse(readFileSync(resolve(path,"../../package.json"),"utf8")) as {version?:string}).version;
 if(found!==version)throw refused("refused","compiler.version",{program,found:String(found),expected:version});
 const pinned=(distributions as readonly Readonly<{host:string;sha256?:string}>[]).find(row=>row.host===host)?.sha256;
 if(pinned===undefined)return;
 const sha256=createHash("sha256").update(readFileSync(path)).digest("hex");
 if(sha256!==pinned)throw refused("refused","compiler.hash",{program,found:sha256.slice(0,12),expected:pinned.slice(0,12)});
}

/** 🔗️ The compiler options a configuration chain sets, the nearer file over the one it extends. */
function chainedOptionsV1(tsconfig:string):Record<string,unknown>{
 let path:string|undefined=tsconfig,held:Record<string,unknown>={};
 while(path!==undefined){
  const config=JSON.parse(readFileSync(path,"utf8")) as {extends?:string;compilerOptions?:Record<string,unknown>};
  held={...config.compilerOptions,...held};
  path=config.extends===undefined?undefined:resolve(dirname(path),config.extends);
 }
 return held;
}

/** 📏️ One measured set of type packages: the files the compiler loads for them alone, and the measured points over that. */
export type TypecheckNativeSetV1=Readonly<{id:string;name:string;types?:readonly string[];installed?:string;baseFiles:number;points:readonly (readonly number[])[]}>;

/** 🗂️ The measured set a configuration checks with: the type packages its chain names, else every installed one (as the run adds them), recognised by the digest of their sorted names. `undefined` for any other set. */
export function typecheckNativeSetV1(configuration:string,limits:TypecheckNativePolicyV1=policy):TypecheckNativeSetV1|undefined{
 const held=JSON.parse(readFileSync(configuration,"utf8")) as {extends:string;compilerOptions?:Record<string,unknown>&{typeRoots?:string[]}};
 const asked={...chainedOptionsV1(held.extends),...held.compilerOptions}.types as readonly string[]|undefined,types=asked??typecheckNativeDefaultsV1(held.extends,held.compilerOptions?.typeRoots??[]).types;
 if(types===undefined)return undefined;
 const key=[...types].sort().join(),digest=createHash("sha256").update(key).digest("hex");
 return (limits.capacity.size.sets as readonly TypecheckNativeSetV1[]).find(set=>set.types===undefined?set.installed===digest:[...set.types].sort().join()===key);
}

/** 🧮️ The number of files the compiler will load for a configuration, as its measured set counts them: the import closure of its files, by the walk alone, plus the files of the type packages. `undefined` past the measured range of the set (the walk stops there) or for type packages nobody measured. The ordinary stage check brings the importers of the changed files along and is therefore past the range in most cases. */
export function typecheckNativeLoadedV1(configuration:string,root:string,limits:TypecheckNativePolicyV1=policy):number|undefined{
 const set=typecheckNativeSetV1(configuration,limits);
 if(set===undefined)return undefined;
 const held=JSON.parse(readFileSync(configuration,"utf8")) as {files?:string[]},most=Math.max(...set.points.map(point=>point[0]!))-set.baseFiles,seen=new Set<string>();
 for(const file of held.files??[]){
  const path=isAbsolute(file)?file:resolve(dirname(configuration),file),closure=importClosureOfFileV1(path,root,undefined,{...VERDICT_REUSE_POLICY_V1,maximumClosureFiles:most+1});
  seen.add(path);
  for(const found of closure.files)seen.add(found);
  if(closure.truncated||seen.size>most)return undefined;
 }
 return seen.size+set.baseFiles;
}

/** ⚖️ The megabytes a run of so many loaded files books before anything was learned, in steps through the measured points: the highest peak of the points up to the first one that loads at least as many, plus the margin and what runs beside the compiler, between the module's own least and first-run figures; the first-run figure past the measured range. Never below a measured peak.
 * @see ./🧪️tests/🧫️fixtures/booking.json */
export function typecheckNativeNeedV1(loaded:number|undefined,limits:TypecheckNativePolicyV1=policy,measured:readonly (readonly number[])[]=limits.capacity.size.sets[0]!.points):number{
 const {firstRunMegabytes,minimumMegabytes,parentMegabytes,size}=limits.capacity,points=[...measured].sort((left,right)=>left[0]!-right[0]!),above=loaded===undefined?-1:points.findIndex(point=>point[0]!>=loaded);
 if(above<0)return firstRunMegabytes;
 const peak=Math.max(...points.slice(0,above+1).map(point=>point[1]!));
 return Math.max(minimumMegabytes,Math.min(firstRunMegabytes,Math.ceil(peak*(10000+size.marginBasisPoints)/10000)+parentMegabytes));
}

/** 🗃️ The class a run learns in: its set and its step (the measured point that covers its loaded files), so that what a large run held never raises a smaller one; past the range or outside the table there is one class for all. */
export function typecheckNativeClassV1(loaded:number|undefined,set:TypecheckNativeSetV1|undefined,limits:TypecheckNativePolicyV1=policy):string{
 const step=loaded===undefined?undefined:set?.points.map(point=>point[0]!).sort((left,right)=>left-right).find(count=>count>=loaded);
 return step===undefined?limits.capacity.classes.beyond:`${limits.capacity.classes.ranged}:${set!.id}:${step}`;
}

/** 🌍️ The options that keep the judgement of a project whose configuration chain sets none, where 7.0.2 changed the default: every installed type package as `types`, and no check of side-effect imports. */
export function typecheckNativeDefaultsV1(tsconfig:string,typeRoots:readonly string[]):Readonly<{types?:readonly string[];noUncheckedSideEffectImports?:boolean}>{
 const held=chainedOptionsV1(tsconfig);
 const packages=typeRoots.filter(folder=>existsSync(folder)).flatMap(folder=>readdirSync(folder).filter(name=>!name.startsWith(".")));
 return Object.freeze({..."types" in held||!packages.length?{}:{types:packages.sort()},..."noUncheckedSideEffectImports" in held?{}:{noUncheckedSideEffectImports:false}});
}

/** 🪓️ The configurations one selection is checked with: its own, with the defaults of 5.9.3 and without a build information file (the two compilers write different ones), one per part of at most `maximumRoots` files. */
export function typecheckNativeConfigurationsV1(configuration:string,limits:TypecheckNativePolicyV1=policy):readonly string[]{
 const held=JSON.parse(readFileSync(configuration,"utf8")) as {extends:string;compilerOptions:Record<string,unknown>&{typeRoots?:string[]};include:string[];files:string[]};
 const {tsBuildInfoFile:_info,...options}=held.compilerOptions,compilerOptions={...options,incremental:false,...typecheckNativeDefaultsV1(held.extends,options.typeRoots??[])};
 return Object.freeze(Array.from({length:Math.max(1,Math.ceil(held.files.length/limits.maximumRoots))},(_,index)=>JSON.stringify({...held,compilerOptions,files:held.files.slice(index*limits.maximumRoots,(index+1)*limits.maximumRoots)})));
}

/** 🧩️ The diagnostics of several parts as one: a diagnostic that two parts report for the same place and code counts once, with its continuation lines. */
export function typecheckNativeUnionV1(outputs:readonly string[]):string{
 const seen=new Set<string>(),kept:string[]=[];
 for(const output of outputs){
  let keep=true;
  for(const line of output.split(/\r?\n/u)){
   if(line===""||/^\s/u.test(line)){if(keep&&line!=="")kept.push(line);continue;}
   const place=/^(.*?\(\d+,\d+\): error TS\d+):/u.exec(line)?.[1]??line;
   keep=!seen.has(place);
   if(keep){seen.add(place);kept.push(line);}
  }
 }
 return kept.join("\n");
}

/** 🧱️ A run that the host ended for memory: no verdict about any type. */
class TypecheckNativeEndedV1 extends Error{}

/** 🎟️ Admits one compiler run for so many megabytes, raised to what its class held before, and passes the ceiling inside the grant less what runs beside the compiler. A run ended for memory teaches its class that it needs more than it was booked. Inside an outer booking that holds less it says so in one line with both figures and runs within it; ended there it is not repeated, because the same booking would end it again. This doubles the booking of `../🛂️capacity/🟦️.ts` (`typecheckBookingV1`, `withTypecheckCompilerCapacityV1`) with this module's policy, because the sync service's code digest holds that file; part B of the switch removes this module and its copy. */
async function withNativeCapacityV1<T>(environment:NodeJS.ProcessEnv,signal:AbortSignal|undefined,need:number,learns:string,limits:TypecheckNativePolicyV1,body:(environment:NodeJS.ProcessEnv,signal:AbortSignal,heapMegabytes:number,preempted:AbortSignal|undefined,booked:number)=>Promise<T>,hold:typeof withHostCapacityV1,write:(line:string)=>void):Promise<T>{
 signal?.throwIfAborted();
 const controller=new AbortController(),forward=()=>controller.abort(signal?.reason);
 signal?.addEventListener("abort",forward,{once:true});
 const control={signal:controller.signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:()=>new Promise<void>(done=>setImmediate(done))};
 const capacity=BUILD_HOST_CAPACITY_POLICY_V1,directory=hostCapacityDirectoryV1(environment),host=hostProfileV1(environment),cold=capacity.gates.typecheck;
 const lineage=Object.freeze([learns]),store=readHostEstimateStoreV1(directory),nowMs=Date.now(),room=hostRunRoomMegabytesV1(capacity,{totalMegabytes:host.totalMegabytes});
 const grown=hostOutgrownFixedMegabytesV1(capacity,store,lineage,need,Number.MAX_SAFE_INTEGER),megabytes=grown>need?grown:need===limits.capacity.firstRunMegabytes?Math.min(need,room):need;
 const declared=requireHostCapacityV1<HostRequestV1>("Request",Object.freeze({id:newHostCapacityIdV1(),operation:"exec",priority:"batch",label:"typecheck compiler",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,minimumMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:cold.cpu,retainReservation:true}));
 const request=rampHostRequestV1(declared,declared,estimateHostRatioV1(capacity,store,lineage,nowMs),grown>need);
 const record=(peakMegabytes:number,jobs:number,activeMilliseconds:number,peakAtMilliseconds:number,endedAtMs:number)=>updateHostEstimateStoreV1(directory,capacity,held=>recordHostOutcomeV1(capacity,held,lineage,{operation:"exec",jobs,peakMegabytes:Math.min(peakMegabytes,room),defaultMegabytes:cold.megabytes,activeMilliseconds,peakAtMilliseconds,endedAtMs,keepPeak:true}),{now:Date.now});
 const learn=async(run:HostRunV1):Promise<void>=>{if(!learnableHostRunV1(run.status,{limited:run.limited===true,pressured:run.pressured===true,overran:run.peakMegabytes>megabytes}))return;await record(run.peakMegabytes,run.jobs,run.activeMilliseconds,run.peakAtMilliseconds,run.endedAtMs);};
 try{
  if(megabytes>room)throw refused("refused","capacity.never-fits",{megabytes,room});
  return await hold({directory,policy:capacity,request,control,environment,learn},async handle=>{
   const granted=handle.reservedMegabytes>0&&!handle.bypassed?handle.reservedMegabytes:megabytes;
   if(!handle.inherited&&granted<megabytes)throw refused("refused","capacity.short-grant",{megabytes,granted});
   const short=handle.inherited&&granted<megabytes;
   if(short)write(["en","de"].map(language=>textV1(TYPECHECK_NATIVE_TEXTS_V1.catalog,"capacity.within-outer",language,{expected:megabytes,held:granted})).join(" / "));
   const heap=typecheckHeapMegabytesV1({compiler:{heap:limits.heap}} as Parameters<typeof typecheckHeapMegabytesV1>[0],host.totalMegabytes),ceiling=Math.min(Math.max(1,granted-limits.capacity.parentMegabytes),heap),began=Date.now();
   try{return await body({...environment,...handle.environment},handle.preempted?AbortSignal.any([control.signal,handle.preempted]):control.signal,ceiling,handle.preempted,megabytes);}
   catch(error){
    if(!(error instanceof TypecheckNativeEndedV1))throw error;
    const ended=Date.now();await record(megabytes,1,ended-began,ended-began,ended);
    if(short)throw refused("failed","capacity.ended-within",{expected:megabytes,held:granted});
    throw error;
   }
  });
 }
 finally{signal?.removeEventListener("abort",forward);}
}

/** 🏃️ One run of the program over one configuration; both streams are collected as bytes and decoded once, so that no chunk border damages a path. */
function runNativeV1(request:Parameters<TypecheckCompileV1>[0],limits:TypecheckNativePolicyV1,program:string,configuration:string,environment:NodeJS.ProcessEnv,signal:AbortSignal,heapMegabytes:number,deadline:number,preempted:AbortSignal|undefined):Promise<Readonly<{status:number|null;output:string}>>{
 return new Promise((finish,fail)=>{
  const script=/\.[cm]?js$/u.test(program),list=request.listOnly===true?["--listFilesOnly"]:request.includeProgram||process.env[USED_RECORD_ENVIRONMENT_V1]!==undefined?["--listFiles"]:[];
  const child=spawn(script?process.execPath:program,[...script?[program]:[],"-p",configuration,...list,...script?[]:["--checkers",String(limits.program.checkers)]],{cwd:request.root,stdio:["ignore","pipe","pipe"],env:{...environment,NO_COLOR:"1",GOMEMLIMIT:`${heapMegabytes}MiB`}});
  const stdout:Buffer[]=[],stderr:Buffer[]=[],end=()=>terminateOwnedChildTree(child),abort=()=>{failure??=signal.reason instanceof Error?signal.reason:new Error("cancelled");end();};
  let bytes=0,stopped=false,failure:Error|undefined,release:(()=>void)|void;
  const collect=(chunks:Buffer[])=>(chunk:Buffer)=>{
   if(failure!==undefined)return;
   bytes+=chunk.byteLength;
   if(bytes<=limits.maximumOutputBytes){chunks.push(chunk);return;}
   failure=refused("failed","compiler.output-limit",{maximum:limits.maximumOutputBytes});
   stdout.length=stderr.length=0;end();
  };
  try{if(request.onSpawn&&child.pid!==undefined)release=request.onSpawn(child.pid,end);}catch(error){failure=error instanceof Error?error:new Error(String(error));end();}
  signal.addEventListener("abort",abort,{once:true});if(signal.aborted)abort();
  const timer=setTimeout(()=>{stopped=true;end();},Math.max(1,deadline-Date.now()));
  child.stdout.on("data",collect(stdout));
  child.stderr.on("data",collect(stderr));
  child.on("error",error=>{clearTimeout(timer);if(child.pid===undefined){signal.removeEventListener("abort",abort);fail(error);}else failure??=error;});
  child.on("close",(status,closed)=>{
   clearTimeout(timer);signal.removeEventListener("abort",abort);release?.();
   const output=Buffer.concat([...stdout,...stderr]).toString("utf8"),cancelled=request.signal?.aborted===true;
   if(!cancelled&&!stopped&&(preempted?.aborted===true||failure===undefined&&(closed==="SIGKILL"||closed==="SIGTERM"||/fatal error: (?:runtime: )?(?:out of memory|cannot allocate memory)/u.test(output)))){fail(new TypecheckNativeEndedV1(closed??"out of memory"));return;}
   if(failure){fail(failure);return;}
   if(status===null&&!stopped){fail(new Error([closed??"UNKNOWN",output.trim()].filter(Boolean).join("\n")));return;}
   finish({status:stopped?null:status,output});
  });
 });
}

/** ⚙️ A compile port of `runTypecheckV1` that checks with the pinned TypeScript 7.0.2 program in place of the JavaScript compiler, started directly like any program below `node_modules`; the selection, the diagnostics and the verdict stay those of the caller.
 * Accepted difference to TypeScript 5.9.3: where a function returning `X|undefined` is wanted, `()=>()=>{}` passes, because 7.0.2 lets that type reach the inner arrow and infers `undefined` (5.9.3 infers `void` and reports TS2322); a declared `():void=>{}` is refused by both. / Angenommener Unterschied zu TypeScript 5.9.3: Wo eine Funktion mit Ergebnis `X|undefined` verlangt ist, besteht `()=>()=>{}`, weil 7.0.2 diesen Typ bis zur inneren Pfeilfunktion reicht und `undefined` ableitet (5.9.3 leitet `void` ab und meldet TS2322); ein erklärtes `():void=>{}` lehnen beide ab. */
export function typecheckNativeCompilerV1(limits:TypecheckNativePolicyV1=policy,write:(line:string)=>void=writeDiagnosticLineV1):TypecheckCompileV1{
 return async request=>{
  const program=typecheckNativeProgramV1(request.root,limits);
  if(!/\.[cm]?js$/u.test(program))verifyTypecheckNativeProgramV1(request.root,program,limits);
  const parts=typecheckNativeConfigurationsV1(request.configuration,limits),loaded=typecheckNativeLoadedV1(request.configuration,request.root,limits);
  const project=parseTypecheckConfigurationV1(basename(request.configuration))?.project??"selection";
  const set=typecheckNativeSetV1(request.configuration,limits),learns=typecheckNativeClassV1(loaded,set,limits);
  const attempt=(need:number)=>withNativeCapacityV1(request.environment??process.env,request.signal,need,learns,limits,async(environment,signal,heapMegabytes,preempted,booked)=>{
   const deadline=Date.now()+request.timeoutMs,results:{status:number|null;output:string}[]=[];
   for(const [index,part] of parts.entries()){
    const configuration=join(dirname(request.configuration),`native-${project}-${createHash("sha256").update(part).digest("hex").slice(0,24)}.json`);
    writeFileSync(configuration,part);
    try{results.push(await runNativeV1(request,limits,program,configuration,environment,signal,heapMegabytes,deadline,preempted));}
    catch(error){if(error instanceof TypecheckNativeEndedV1)error.cause=booked;throw error;}
    finally{rmSync(configuration,{force:true});}
    if(results[index]!.status===null)break;
   }
   const stopped=results.some(result=>result.status===null),status=stopped?null:Math.max(...results.map(result=>result.status!)),output=results.length===1?results[0]!.output:typecheckNativeUnionV1(results.map(result=>result.output));
   if(!stopped&&request.includeProgram){const listed=typecheckCompilerFilesV1(output,request.root);return {status,output:listed.output,files:[...new Set(listed.files)]};}
   return {status,output:stopped?output+"\n[timeout]":request.listOnly===true?output:typecheckSplitFileListV1(output,request.root)};
  },request.capacity??withHostCapacityV1,write);
  const need=typecheckNativeNeedV1(loaded,limits,set?.points);
  try{return await attempt(need);}
  catch(first){
   if(!(first instanceof TypecheckNativeEndedV1))throw first;
   const booked=first.cause as number,larger=Math.max(limits.capacity.firstRunMegabytes,Math.ceil(booked*limits.capacity.repeatBasisPoints/10000));
   try{return await attempt(larger);}
   catch(second){
    if(second instanceof TypecheckNativeEndedV1)throw refused("failed","capacity.ended",{megabytes:second.cause as number});
    throw second;
   }
  }
 };
}

/** 🚉️ The compile port of the land gate, the stage commands and `repo typecheck`. */
export const typecheckNativeCompileV1:TypecheckCompileV1=typecheckNativeCompilerV1();
