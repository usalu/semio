import {readdir} from "node:fs/promises";
import {join} from "node:path";
import {resolveLanguageV1} from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {writeDiagnosticLineV1,writeResultLineV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import {readBoundedRecordV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";
import {mapBoundedV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts";
import {storeGateV1} from "../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {HOSTS_POLICY_V1,hostsReportV1,hostsTextLinesV1,hostsTextV1,validateHostRecordV1,validateHostsReportV1,type HostRecordV1,type HostsAttestV1,type HostsFactsV1,type HostsLanguageV1,type HostsMirrorV1,type HostsReportV1,type HostsSchedulerMachineV1,type HostsSchedulerWorkerV1,type HostsSourceV1,type HostStateV1} from "../🟦️.ts";
import {AWAKE_POLICY_V1,awakeRecordErrorsV1,type AwakeRecordV1} from "../../../🌐️remote-execution/🛰️sidecar/☕️awake/🟦️.ts";
import {READY_PROMOTED_POLICY_V1} from "../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🍽️serving/📅️promoted/🟦️.ts";
import {PROMOTION_FAILURE_POLICY_V1} from "../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🍽️serving/🟦️.ts";
import waiters from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/⏳️published-waiters/🔣️.json" with {type:"json"};
import {HOST_RECORD_FILE_V1} from "../📟️probe/🟦️.ts";

/** 🖥️ `repo fleet status --section=hosts`: one row per worker with cores, load, CPU, memory, swap, disk, power, thermal state, remote execution use and freshness, the decision free or busy and the totals of the fleet; with `--json` the closed report. Reads the host records of the fleet store, the warden memory mirrors (fallback for a worker without host record), the scheduler (running, slots, headroom) and the wall outlets; changes nothing.
 * @see ../🧬️schema/🔣️.json */
export type HostsArgumentsV1=Readonly<{json:boolean;origin?:string;state?:HostStateV1}>;
export type HostsReadersV1=Readonly<{store:()=>Promise<string|undefined>;scheduler:()=>Promise<Readonly<{machines:Readonly<Record<string,HostsSchedulerMachineV1>>;workers:Readonly<Record<string,readonly HostsSchedulerWorkerV1[]>>}>|undefined>;read:(path:string)=>Promise<string|undefined>;list:(path:string)=>Promise<readonly string[]>}>;
export type HostsCommandPortsV1=Readonly<{readers?:HostsReadersV1;now?:()=>number;refuse?:(text:string)=>void}>;
const STATES:readonly HostStateV1[]=["free","busy","stale","offline","unknown"],policy=HOSTS_POLICY_V1;
const both=(key:string,values:Readonly<Record<string,string|number>>={}):string=>hostsTextV1("en",key,values)+"\n"+hostsTextV1("de",key,values);

/** 🧷️ Reads the arguments the hosts view accepts besides `--section=hosts`: `--json`, `--origin=<id>`, `--state=<state>`, the global `--language`; `--detail` is accepted and changes nothing. Anything else is refused in both languages. */
export function hostsArgumentsV1(args:readonly string[]):HostsArgumentsV1{
 let json=false,origin:string|undefined,state:HostStateV1|undefined;const seen=new Set<string>();
 for(let at=1;at<args.length;at++){
  const argument=args[at]!,separator=argument.indexOf("="),name=separator<0?argument:argument.slice(0,separator),takes=["--origin","--section","--state","--language","--limit"].includes(name);
  const value=separator>=0?argument.slice(separator+1):takes?args[++at]:undefined;
  if(takes&&(value===undefined||value===""||(separator<0&&value.startsWith("-"))))throw Error(both("error.syntax"));
  if(!takes&&separator>=0)throw Error(both("error.syntax"));
  if(name==="--language"||name==="--limit"||name==="--detail"||name==="--section")continue;
  if(seen.has(name)||!["--json","--origin","--state"].includes(name))throw Error(both("error.syntax"));
  seen.add(name);
  if(name==="--json")json=true;
  else if(name==="--origin")origin=value!;
  else{if(!STATES.includes(value as HostStateV1))throw Error(both("error.state",{state:value!,list:STATES.join(", ")}));state=value as HostStateV1;}
 }
 return Object.freeze({json,...origin===undefined?{}:{origin},...state===undefined?{}:{state}});
}

const record=(text:string|undefined):unknown=>{if(text===undefined)return undefined;try{return JSON.parse(text);}catch{return undefined;}};

export async function systemReadersV1(root:string,environment:NodeJS.ProcessEnv,signal:AbortSignal):Promise<HostsReadersV1>{
 return {
  store:async()=>{
   const {fleetStoreRootV1}=await import("../../../🌐️remote-cache/🛰️fleet/🟦️.ts"),store=environment.SEMIO_FLEET_STORE_ROOT??fleetStoreRootV1(root);
   if(store===undefined||store==="")return undefined;
   await storeGateV1.settle(store);
   const skipped=storeGateV1.skip(store);if(skipped!==undefined)throw Error(skipped.en);
   return store;
  },
  read:async path=>(await readBoundedRecordV1(path,policy.store.maximumRecordBytes,{signal}))?.text,
  list:async path=>(await readdir(path,{withFileTypes:true}).catch(()=>[])).filter(row=>row.isDirectory()||row.isFile()).map(row=>row.name).sort(),
  scheduler:async()=>{
   const {readRemoteExecutionFleetLoadV1}=await import("../../../🌐️remote-execution/🚢️status/🟦️.ts"),{remoteCacheFetchV1}=await import("../../../🌐️remote-cache/🛰️fleet/🟦️.ts");
   const timeoutMilliseconds=policy.scheduler.timeoutMilliseconds,load=await readRemoteExecutionFleetLoadV1({root,environment,signal,timeoutMilliseconds});
   if(load===undefined)return undefined;
   const call=remoteCacheFetchV1({...environment,SEMIO_WORKSPACE_ROOT:root},{root,audience:"execution",roleOf:()=>"submit"});
   const answer=await call(load.scheduler.replace(/\/+$/u,"")+"/status",{signal:AbortSignal.any([signal,AbortSignal.timeout(timeoutMilliseconds)])}).then(async response=>response.ok?await response.json() as {workers?:readonly {origin?:string;concurrency:number;running:number;headroom:boolean;draining:boolean}[]}:undefined,()=>undefined);
   const machines:Record<string,HostsSchedulerMachineV1>={},workers:Record<string,HostsSchedulerWorkerV1[]>={};
   for(const row of load.table.machines)machines[row.origin]={platform:row.platform.key,cores:row.capacity.cores,load:row.load,pressure:row.pressure,availableMegabytes:row.availableMegabytes??null,queued:row.queued,headroom:row.headroom,state:row.worker.state};
   for(const row of answer?.workers??[])if(row.origin!==undefined)(workers[row.origin]??=[]).push({concurrency:row.concurrency,running:row.running,headroom:row.headroom,draining:row.draining});
   return {machines,workers};
  },
 };
}

/** 🧷️ A record that only explains a finding, within the size its writer keeps: `undefined` when absent, a text no schema accepts when it is too large, not JSON or unreadable; it never fails the view. */
async function reasonRecordV1(readers:HostsReadersV1,path:string,maximumBytes:number):Promise<unknown>{
 const text=await readers.read(path).catch(()=>"");
 if(text===undefined)return undefined;
 return Buffer.byteLength(text)>maximumBytes?"":record(text)??"";
}

/** 🧺️ Collects the facts of the view: every origin directory of the store (host record and memory mirror), the scheduler rows and the fresh wall outlets; a failing source is reported in `sources` and leaves its facts absent. */
export async function collectHostsFactsV1(readers:HostsReadersV1,now:number):Promise<HostsFactsV1>{
 const sources:HostsSourceV1[]=[],records:Record<string,HostRecordV1|null>={},mirrors:Record<string,HostsMirrorV1|null>={},attests:Record<string,HostsAttestV1|null>={},awakes:Record<string,AwakeRecordV1|null>={},promoted:Record<string,unknown>={},refusals:Record<string,unknown>={},waiting:Record<string,unknown>={};
 let origins:string[]=[],outletWatts:number|null=null,store:string|undefined;
 try{store=await readers.store();if(store===undefined)throw Error(both("error.store"));sources.push({id:"store",ok:true});}
 catch(error){sources.push({id:"store",ok:false,error:error instanceof Error?error.message:String(error)});}
 if(store!==undefined){
  const base=join(store,policy.store.origins);
  origins=(await readers.list(base)).filter(name=>/^g[0-9]+-(server|m[0-9]+)$/u.test(name));
  await mapBoundedV1(origins,policy.store.parallelReads,async origin=>{
   const own=record(await readers.read(join(base,origin,HOST_RECORD_FILE_V1))),mirror=record(await readers.read(join(base,origin,"memory.json"))) as {atMs?:number;absent?:boolean;host?:{totalMegabytes?:number;availableMegabytes?:number;swapUsedMegabytes?:number|null;pressure?:HostsMirrorV1["pressure"]}}|undefined;
   const attest=record(await readers.read(join(base,origin,policy.store.attest))) as Partial<HostsAttestV1>|undefined;
   attests[origin]=typeof attest?.wallMs==="number"&&typeof attest.sync==="boolean"?{wallMs:attest.wallMs,sync:attest.sync,...typeof attest.publishGround==="string"?{publishGround:attest.publishGround}:{}}:null;
   promoted[origin]=record(await readers.read(join(base,origin,READY_PROMOTED_POLICY_V1.name)));
   refusals[origin]=await reasonRecordV1(readers,join(base,origin,PROMOTION_FAILURE_POLICY_V1.name),PROMOTION_FAILURE_POLICY_V1.maximumBytes);
   waiting[origin]=await reasonRecordV1(readers,join(base,origin,waiters.file),waiters.maximumBytes);
   const awake=record(await readers.read(join(base,origin,AWAKE_POLICY_V1.file)));
   awakes[origin]=awake!==undefined&&awakeRecordErrorsV1(awake).length===0&&(awake as AwakeRecordV1).origin===origin?awake as AwakeRecordV1:null;
   records[origin]=own!==undefined&&validateHostRecordV1(own).length===0&&(own as HostRecordV1).origin===origin?own as HostRecordV1:null;
   mirrors[origin]=mirror?.host!==undefined&&mirror.absent!==true&&typeof mirror.atMs==="number"&&typeof mirror.host.totalMegabytes==="number"&&typeof mirror.host.availableMegabytes==="number"?{atMs:mirror.atMs,totalMegabytes:mirror.host.totalMegabytes,availableMegabytes:mirror.host.availableMegabytes,swapUsedMegabytes:mirror.host.swapUsedMegabytes??null,pressure:mirror.host.pressure??"normal"}:null;
  });
  try{
   const power=join(store,policy.store.power),files=(await readers.list(power)).filter(name=>/^g[0-9]+-(server|m[0-9]+)\.json$/u.test(name));let newest=0;
   for(const name of files){
    const value=record(await readers.read(join(power,name))) as {at?:number;outlets?:Record<string,{watts?:number;at?:number;error?:string}>}|undefined;
    if(value?.at===undefined||value.outlets===undefined||now-value.at>policy.freshness.liveSeconds*1000||value.at<newest)continue;
    newest=value.at;outletWatts=Math.round(Object.values(value.outlets).filter(row=>typeof row.watts==="number"&&typeof row.at==="number"&&now-row.at<=policy.freshness.liveSeconds*1000).reduce((sum,row)=>sum+row.watts!,0)*10)/10;
   }
   sources.push({id:"power",ok:true});
  }catch(error){sources.push({id:"power",ok:false,error:error instanceof Error?error.message:String(error)});}
 }
 let machines:Record<string,HostsSchedulerMachineV1|null>={},workers:Record<string,readonly HostsSchedulerWorkerV1[]>={};
 try{
  const scheduler=await readers.scheduler();
  if(scheduler!==undefined){machines=scheduler.machines;workers=scheduler.workers;origins=[...new Set([...origins,...Object.keys(machines),...Object.keys(workers)])];}
  sources.push({id:"scheduler",ok:scheduler!==undefined,...scheduler===undefined?{error:"no scheduler published"}:{}});
 }catch(error){sources.push({id:"scheduler",ok:false,error:error instanceof Error?error.message:String(error)});}
 return {atMs:now,origins,records,mirrors,machines,workers,outletWatts,sources,attests,awakes,promoted,refusals,waiting};
}

/** ▶️ Runs the hosts view for `repo fleet status --section=hosts ...`: prints the table and totals in the chosen language, or with `--json` the report validated against its schema. Exit 0; 1 when no fleet store is available; 2 for a usage error. */
export async function runFleetHostsCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void=writeResultLineV1,ports:HostsCommandPortsV1={}):Promise<number>{
 const refuse=ports.refuse??writeDiagnosticLineV1;
 let parsed:HostsArgumentsV1;try{parsed=hostsArgumentsV1(args);}catch(error){refuse(error instanceof Error?error.message:both("error.syntax"));return policy.exit.usage;}
 const language:HostsLanguageV1=resolveLanguageV1(["en","de"] as const,args,environment).language,now=(ports.now??Date.now)();
 const controller=new AbortController(),readers=ports.readers??await systemReadersV1(root,environment,controller.signal),timer=setTimeout(()=>controller.abort(),30000);
 try{
  const facts=await collectHostsFactsV1(readers,now);
  if(facts.sources.find(source=>source.id==="store")?.ok!==true){refuse(both("error.store"));return policy.exit.unavailable;}
  if(parsed.origin!==undefined&&!facts.origins.includes(parsed.origin)){refuse(both("error.origin",{origin:parsed.origin,list:facts.origins.join(", ")}));return policy.exit.usage;}
  const whole=hostsReportV1(facts),workers=whole.workers.filter(row=>(parsed.origin===undefined||row.origin===parsed.origin)&&(parsed.state===undefined||row.state===parsed.state)),report:HostsReportV1=parsed.origin===undefined&&parsed.state===undefined?whole:{...whole,workers};
  const problems=validateHostsReportV1(report);if(problems.length>0)throw Error(hostsTextV1(language,"error.invalid",{details:problems.slice(0,3).join("; ")}));
  if(parsed.json)write(JSON.stringify(report,null,2));
  else for(const line of hostsTextLinesV1(language,report))write(line);
  return 0;
 }finally{clearTimeout(timer);}
}
