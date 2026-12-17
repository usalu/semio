import {bootstrapRepoCommandV1,type RepoExecutableV1} from "../../📥️caller/🚪️command/🟦️.ts";
import {spawn} from "node:child_process";
import {createRequire} from "node:module";
import {appendFileSync,closeSync,openSync} from "node:fs";
import {statSync} from "node:fs";
import {mkdir,readFile,stat,writeFile} from "node:fs/promises";
import {setPriority} from "node:os";
import {MACHINE_STATE_PROTOCOL_V1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {dirname,join} from "node:path";
import {CACHE_GC_LIMITS_V1} from "../🧬️schema/🟦️.ts";
import {repoCacheDirectory} from "../../../⚡️caching/📍️path/🟦️.ts";
import {repositoryCacheBudgetV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {cacheLedgerV1,cacheTextV1,type CacheLedgerV1} from "../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {nativeFreeSpaceSyncV1,nativePartitionOfV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";

/** 🚦️ What a writer that just looked at the graph image's free space should do about optional caches. */
export type GraphCollectorDecisionV1="launch"|"enough"|"throttled"|"failed";
/** ⏱️ Between two background launches nobody starts a third: the collector is single-flight, the stamp only stops a storm of writers from spawning processes. */
export const GRAPH_COLLECTOR_INTERVAL_MS_V1=CACHE_GC_LIMITS_V1.graphCollectorIntervalMilliseconds;
/** ⏲️ The products collector measures trees, so a persistent shortage that only claimed slots can relieve waits longer between two launches. */
export const PRODUCTS_COLLECTOR_INTERVAL_MS_V1=CACHE_GC_LIMITS_V1.productsCollectorIntervalMilliseconds;
const environmentKeys=Object.freeze(["PATH","HOME","USERPROFILE","TMPDIR","TEMP","TMP","SystemRoot","ComSpec","LANG","LANGUAGE","LC_ALL","LC_MESSAGES","SEMIO_LANGUAGE","SEMIO_HOST_CAPACITY_DIRECTORY",MACHINE_STATE_PROTOCOL_V1.environment,...(createRequire(import.meta.url)("../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/🟨️.cjs").selectedManagerV1("javascript").hostEnvironment as readonly string[])]);

type RetainedGraphUsageV1=Readonly<{usedBytes:number;targetBytes:number}>;

/** 🧯️ The wait before the next launch of a collector that found the image pressed again after `streak` launches in a row: the interval doubles with every launch and ends at `collectorBackoffMaximumMilliseconds`, so a shortage that collecting does not relieve is not retried every few minutes for ever and explicit commands get the room. Pure.
 * @see ../🧪️tests/🚀️launch/🟦️.ts */
export function collectorBackoffIntervalV1(intervalMs:number,streak:number):number{
 return Math.min(Math.max(intervalMs,CACHE_GC_LIMITS_V1.collectorBackoffMaximumMilliseconds),intervalMs*2**Math.min(30,Math.max(0,Math.floor(streak))));
}

/** 🧮️ Launches at most once per interval, which doubles with every launch in a row while the image stays pressed when physical free space or the retained optional graph quota needs relief. */
export function graphCollectorDecisionV1(input:Readonly<{availableBytes:number;softBytes:number;nowMs:number;lastLaunchMs:number|null;minimumIntervalMs:number;streak?:number;retained?:RetainedGraphUsageV1}>):GraphCollectorDecisionV1{
 const retainedFull=input.retained!==undefined&&input.retained.usedBytes>input.retained.targetBytes;
 if(input.availableBytes>=input.softBytes&&!retainedFull)return "enough";
 if(input.lastLaunchMs!==null&&input.nowMs-input.lastLaunchMs<collectorBackoffIntervalV1(input.minimumIntervalMs,input.streak??0))return "throttled";
 return "launch";
}

/** 🌱️ The clean environment of the detached collector: the original invocation envelope of the writer must never leak into a new top-level command. */
export function graphCollectorEnvironmentV1(environment:Readonly<Record<string,string|undefined>>):Readonly<Record<string,string>>{
 const kept:Record<string,string>={SEMIO_CACHE_BACKGROUND:"1"};
 for(const key of environmentKeys){const value=environment[key];if(value!==undefined)kept[key]=value;}
 return kept;
}

/** 🚪️ Starts cache collection through the build route available to both repository launchers. */
export function backgroundCacheCollectorCommandV1(workspace:string,args:readonly string[],environment:Readonly<Record<string,string|undefined>>,command:RepoExecutableV1=[environment.SEMIO_REPO_BINARY||"repo"]){
 return bootstrapRepoCommandV1(workspace,["cache","gc",...args],graphCollectorEnvironmentV1(environment),command);
}

/** 🔌️ The host side of a launch: clock, stamp file, process start (its output goes to a log file, a failure to start is appended to it), the status file and the report line of a failed launch; tests replace them. */
export type GraphCollectorPortsV1=Readonly<{now():number;readStamp(path:string):Promise<number|null>;writeStamp(path:string):Promise<void>;readStreak(path:string):Promise<number>;writeStreak(path:string,streak:number):Promise<void>;start(command:string,args:readonly string[],options:Readonly<{cwd:string;env:Readonly<Record<string,string>>;log:string}>):void;writeStatus(path:string,text:string):Promise<void>;report(line:string):void;environment:Readonly<Record<string,string|undefined>>;command?:RepoExecutableV1}>;

export const collectorPortsDefaultsV1=():GraphCollectorPortsV1=>({
 now:()=>Date.now(),
 readStamp:async path=>stat(path).then(row=>row.mtimeMs,()=>null),
 writeStamp:async path=>{await mkdir(dirname(path),{recursive:true});await writeFile(path,"");},
 readStreak:async path=>readFile(path,"utf8").then(text=>Math.max(0,Number.parseInt(text,10)||0),()=>0),
 writeStreak:async(path,streak)=>{await mkdir(dirname(path),{recursive:true});await writeFile(path,String(streak));},
 start:(command,args,options)=>{
  const fd=openSync(options.log,"w");
  try{const child=spawn(command,[...args],{cwd:options.cwd,env:{...options.env},detached:true,stdio:["ignore",fd,fd],windowsHide:true});child.on("error",error=>{appendFileSync(options.log,"launch failed: "+error.message+"\n");});child.unref();if(child.pid!==undefined)try{setPriority(child.pid,10);}catch(error){appendFileSync(options.log,"priority not lowered: "+String((error as Error).message)+"\n");}}
  finally{closeSync(fd);}
 },
 writeStatus:async(path,text)=>{await mkdir(dirname(path),{recursive:true});await writeFile(path,text);},
 report:line=>{console.error(line);},
 environment:process.env
});

/** 🎯️ One background collector: the ledger area whose `reclaim` rule decides, the arguments of its `repo cache gc` command, the base name of its stamp, log and status files and the text of a failed launch. */
export type CollectorTargetV1=Readonly<{area:string;arguments:readonly string[];name:string;failed:string;intervalMs:number}>;
const graphTarget:CollectorTargetV1=Object.freeze({area:"graph-inference",arguments:["--area=graph-inference"],name:"graph-collector",failed:"gc.graph.launch.failed",intervalMs:GRAPH_COLLECTOR_INTERVAL_MS_V1}),productsTarget:CollectorTargetV1=Object.freeze({area:"bazel-workspaces",arguments:["--area=bazel-workspaces,bazel-outputs"],name:"products-collector",failed:"gc.products.launch.failed",intervalMs:PRODUCTS_COLLECTOR_INTERVAL_MS_V1});


/** 🧹️ Selects the detached graph cleanup before it enters the host capacity queue. */
export function backgroundGraphCollectorInvocationV1(args:readonly string[],environment:Readonly<Record<string,string|undefined>>):boolean{
 return environment.SEMIO_CACHE_BACKGROUND==="1"&&args.length===3&&args[0]==="cache"&&args[1]==="gc"&&args[2]===graphTarget.arguments[0];
}

/** 🔐️ Keeps one detached graph collector queued or running per checkout. */
export async function tryAcquireGraphCollectorAdmissionV1(directory:string,workspace:string){
 const{acquireResourceLease,ResourceLeaseTimeoutErrorV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts");
 try{return await acquireResourceLease({directory,resource:"repository-graph-optional-collector-admission:"+workspace,mode:"exclusive",timeoutMs:0,signal:new AbortController().signal});}
 catch(error){if(error instanceof ResourceLeaseTimeoutErrorV1)return undefined;throw error;}
}

export async function launchCollectorV1(workspace:string,availableBytes:number,target:CollectorTargetV1,overrides:Partial<GraphCollectorPortsV1>,given:CacheLedgerV1|undefined,retained?:RetainedGraphUsageV1):Promise<GraphCollectorDecisionV1>{
 const ports={...collectorPortsDefaultsV1(),...overrides};let ledger:CacheLedgerV1;
 try{ledger=given??cacheLedgerV1();}catch(error){ports.report(["en","de"].map(language=>cacheTextV1(language as "en"|"de",target.failed,{message:String((error as Error).message)})).join("\n"));return "failed";}
 const area=ledger.areas.find(row=>row.id===target.area),soft=area?.reclaim?.softAvailableBytes;
 if(soft===undefined)return "enough";
 const stamp=repoCacheDirectory(workspace,"build",target.name+".stamp"),log=repoCacheDirectory(workspace,"build",target.name+".log"),streakFile=repoCacheDirectory(workspace,"build",target.name+".streak"),status=repoCacheDirectory(workspace,"build",target.name+".status.json"),now=ports.now(),streak=await ports.readStreak(streakFile),decision=graphCollectorDecisionV1({availableBytes,softBytes:soft,nowMs:now,lastLaunchMs:await ports.readStamp(stamp),minimumIntervalMs:target.intervalMs,streak,...retained===undefined?{}:{retained}});
 if(decision==="enough"&&streak>0)try{await ports.writeStreak(streakFile,0);}catch{}
 if(decision!=="launch")return decision;
 try{
  await ports.writeStamp(stamp);
  await ports.writeStreak(streakFile,streak+1);
  const [command,args,env]=backgroundCacheCollectorCommandV1(workspace,target.arguments,ports.environment,ports.command);
  ports.start(command,args,{cwd:workspace,env,log});
 }
 catch(error){
  const message=String((error as Error).message);
  try{await ports.writeStatus(status,JSON.stringify({version:1,atMs:now,state:"failed",message})+"\n");}catch(statusError){ports.report("status: "+String((statusError as Error).message));}
  ports.report(["en","de"].map(language=>cacheTextV1(language as "en"|"de",target.failed,{message})).join("\n"));
  return "failed";
 }
 return decision;
}

/** 🚀️ Starts the graph optional-cache collector as a detached, low-priority `repo cache gc --area=graph-inference` (output in `graph-collector.log` of the build area) when the image has less free space than the ledger's soft threshold but more than the hard floor; never waits for it and never fails the writer: a collector that cannot start is reported on the writer's stderr in both languages, recorded in `graph-collector.status.json` and returned as `failed`. Returns the decision taken. */
export async function launchGraphOptionalCollectorV1(workspace:string,availableBytes:number,overrides:Partial<GraphCollectorPortsV1>={},ledger?:CacheLedgerV1,retained?:RetainedGraphUsageV1):Promise<GraphCollectorDecisionV1>{return launchCollectorV1(workspace,availableBytes,graphTarget,overrides,ledger,retained);}

/** 🔰️ Starts the products collector as a detached, low-priority `repo cache gc --area=bazel-workspaces,bazel-outputs` (output in `products-collector.log` of the build area) below the soft threshold the ledger declares for the Bazel workspaces; single-flight (the stamp allows one launch per interval and the collector itself takes the session collector lease without waiting), never waits for it and never fails the writer. */
export async function launchProductsCollectorV1(workspace:string,availableBytes:number,overrides:Partial<GraphCollectorPortsV1>={},ledger?:CacheLedgerV1):Promise<GraphCollectorDecisionV1>{return launchCollectorV1(workspace,availableBytes,productsTarget,overrides,ledger);}

/** 🕸️ What any graph loader does about a pressed image before it loads the graph: it reads the free space of the mounted graph image through `measure` (the default statfs of the mount; `undefined` means the image is not mounted, which counts as free) and launches the single-flight background collector below the soft threshold. Never waits, never throws. */
export async function launchGraphCollectorIfPressedV1(workspace:string,overrides:Partial<GraphCollectorPortsV1>={},measure:(workspace:string)=>number|undefined=mountedGraphFreeBytesV1):Promise<GraphCollectorDecisionV1|"unmounted">{
 try{
  const available=measure(workspace);
  return available===undefined?"unmounted":await launchGraphOptionalCollectorV1(workspace,available,overrides);
 }catch{return "unmounted";}
}

/** 🆘️ What a writer that met a full graph image needs from the machine: the free bytes of the mounted image, the clock and one collector run to its end (its exit code, `null` when it was cancelled or could not start); tests replace them. */
export type GraphReliefPortsV1=Readonly<{now():number;freeBytes(workspace:string):number|undefined;run(command:string,args:readonly string[],options:Readonly<{cwd:string;env:Readonly<Record<string,string>>;log:string;signal?:AbortSignal}>):Promise<number|null>;environment:Readonly<Record<string,string|undefined>>;command?:RepoExecutableV1}>;
/** 🧾️ What one relief of a full graph image did: whether a collector ran to its end, the free bytes of the image before and after, and whether the writer should write again (`relieved`: bytes came free). */
export type GraphReliefV1=Readonly<{ran:boolean;beforeBytes:number;afterBytes:number;relieved:boolean}>;
/** ⏳️ After a relief that freed nothing the next one waits this long, so a writer that meets an image full of held data does not collect in a loop. */
export const GRAPH_RELIEF_BACKOFF_MS_V1=CACHE_GC_LIMITS_V1.graphCollectorIntervalMilliseconds;
const reliefDefaultsV1=():GraphReliefPortsV1=>({
 now:()=>Date.now(),freeBytes:mountedGraphFreeBytesV1,environment:process.env,
 run:(command,args,options)=>new Promise(resolve=>{
  if(options.signal?.aborted){resolve(null);return;}
  const fd=openSync(options.log,"w");
  try{
   const child=spawn(command,[...args],{cwd:options.cwd,env:{...options.env},stdio:["ignore",fd,fd],windowsHide:true,...options.signal===undefined?{}:{signal:options.signal}});
   child.on("error",error=>{try{appendFileSync(options.log,"relief failed: "+error.message+"\n");}catch{}resolve(null);});
   child.on("close",code=>resolve(code));
   if(child.pid!==undefined)try{setPriority(child.pid,5);}catch{}
  }catch{resolve(null);}
  finally{closeSync(fd);}
 })
});
const reliefInFlightV1=new Map<string,Promise<GraphReliefV1>>(),reliefEmptyAtV1=new Map<string,number>();
/** 🆘️ Collects the graph image now, to the end, because a writer met `ENOSPC` on it: it runs the same single-flight `repo cache gc --area=graph-inference` the background pressure collector runs (never evicting held, leased or recent units, those are the rules of the collector itself), shares one run between all writers that fail together, and answers whether bytes came free, so the writer writes again instead of failing a build while collectable data exists. After a run that freed nothing it does not collect again for `GRAPH_RELIEF_BACKOFF_MS_V1`. Never throws.
 * @see ../../📥️inputs/💾️storage/🟨️.mjs the optional writers launch the same collector under pressure */
export function relieveFullGraphImageV1(workspace:string,options:Readonly<{signal?:AbortSignal;ports?:Partial<GraphReliefPortsV1>}>={}):Promise<GraphReliefV1>{
 const ports={...reliefDefaultsV1(),...options.ports},shared=reliefInFlightV1.get(workspace);
 if(shared!==undefined)return shared;
 let measured:number|undefined;try{measured=ports.freeBytes(workspace);}catch{}
 const before=measured??0,none:GraphReliefV1={ran:false,beforeBytes:before,afterBytes:before,relieved:false};
 if(measured===undefined||options.signal?.aborted||ports.now()-(reliefEmptyAtV1.get(workspace)??-Infinity)<GRAPH_RELIEF_BACKOFF_MS_V1)return Promise.resolve(none);
 const work=(async():Promise<GraphReliefV1>=>{
  try{
   const[command,args,env]=backgroundCacheCollectorCommandV1(workspace,graphTarget.arguments,ports.environment,ports.command),code=await ports.run(command,args,{cwd:workspace,env,log:repoCacheDirectory(workspace,"build",graphTarget.name+".relief.log"),...options.signal===undefined?{}:{signal:options.signal}});
   if(code!==0||options.signal?.aborted)return none;
   const after=ports.freeBytes(workspace)??before,relieved=after>before;
   if(relieved)reliefEmptyAtV1.delete(workspace);else reliefEmptyAtV1.set(workspace,ports.now());
   return{ran:true,beforeBytes:before,afterBytes:after,relieved};
  }catch{return none;}
 })().finally(()=>{reliefInFlightV1.delete(workspace);});
 reliefInFlightV1.set(workspace,work);
 return work;
}

/** 🛍️ What any loader does about a pressed products image: it reads the free space of the mounted image (`undefined` means not mounted, which counts as free) and launches the single-flight background collector below the soft threshold. Never waits, never throws. */
export async function launchProductsCollectorIfPressedV1(workspace:string,overrides:Partial<GraphCollectorPortsV1>={},measure:(workspace:string)=>number|undefined=mountedProductsFreeBytesV1):Promise<GraphCollectorDecisionV1|"unmounted">{
 try{
  const available=measure(workspace);
  return available===undefined?"unmounted":await launchProductsCollectorV1(workspace,available,overrides);
 }catch{return "unmounted";}
}

/** 📏️ The free bytes of the mounted image of a partition of a workspace, undefined while the image is not mounted. */
function mountedPartitionFreeBytesV1(workspace:string,partition:"graph"|"products"|"tools"):number|undefined{
 const directory=repositoryCacheBudgetV1(workspace).partitions[partition].directory,mount=join(directory,"m"),native=nativePartitionOfV1(mount);
 if(native?.directory===directory?!native.attached:statSync(mount).dev===statSync(directory).dev)return undefined;
 return nativeFreeSpaceSyncV1(mount)?.availableBytes;
}
/** 🆓️ The free bytes of the mounted graph image of a workspace, undefined while the image is not mounted. */
export const mountedGraphFreeBytesV1=(workspace:string):number|undefined=>mountedPartitionFreeBytesV1(workspace,"graph");
/** 💿️ The free bytes of the mounted products image of a workspace, undefined while the image is not mounted. */
export const mountedProductsFreeBytesV1=(workspace:string):number|undefined=>mountedPartitionFreeBytesV1(workspace,"products");
/** 🧠️ The free bytes of the mounted tools image of a workspace, undefined while the image is not mounted. */
export const mountedToolsFreeBytesV1=(workspace:string):number|undefined=>mountedPartitionFreeBytesV1(workspace,"tools");
