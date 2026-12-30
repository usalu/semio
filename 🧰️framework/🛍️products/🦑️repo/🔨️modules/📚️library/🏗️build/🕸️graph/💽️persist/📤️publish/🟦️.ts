/** 📤️ The fleet side of the sealed plan: the builder (the largest ready or execute-only worker, `g1-server` otherwise) publishes the bodies of its verified halves to the content store and the remote cache through the one fleet blob client and, last, the seal as a receipt beside the green generations (`<store>/v1/fleet/plan/<format>/<time>-<digest>.json`, temporary file and rename, the newest few kept); a worker fetches a body only when the seal names it, checks its hash and then adopts it through the same live checks as a local record. Nothing here throws into a read: a failing tier is a miss.
 * @see ../🟨️.mjs
 * @see ../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts `greenPublishV1` */
import {createHash,randomBytes} from "node:crypto";
import {mkdirSync,readdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {fleetBlobBytesV1,fleetBlobPublishBytesV1,fleetBlobStorePathV1,fleetFetchContextV1,fleetFetchSettleV1,type FleetFetchContextV1} from "../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts";
import {chooseBuilderV1,describeVerdictV1,installHalfBodyV1,listHalvesV1,sealPlanV1,verifySealV1,type BuilderWorkerV1,type PlanSealV1} from "../🟨️.mjs";

const KEEP=4,MAXIMUM_RECEIPT_BYTES=16*1048576;
const sha256=(text:string)=>createHash("sha256").update(text).digest("hex");
/** 📂️ The directory of the plan receipts of one format in the group store. */
export const planReceiptDirectoryV1=(storeRoot:string,format:string)=>join(storeRoot,"v1","fleet","plan",sha256(format).slice(0,16));
const receiptsOf=(storeRoot:string,format:string):string[]=>{try{return readdirSync(planReceiptDirectoryV1(storeRoot,format)).filter(name=>name.endsWith(".json")&&!name.startsWith(".")).sort().reverse();}catch{return [];}};

/** 📤️ Publishes the verified halves of one format and registry and then their seal, only when this worker is the builder; the progress and the cancel signal are checked between blobs, a seal is never written before every blob is in the store. */
export async function publishSealedPlanV1(input:{context:FleetFetchContextV1;root:string;format:string;registryDigest:string;sourceDigest:string;membershipDigest:string;origin:string;workers:readonly BuilderWorkerV1[];signal?:AbortSignal;progress?:(done:number,total:number)=>void}):Promise<{published:boolean;reason?:string;text:string;owners:number}>{
 const builder=chooseBuilderV1(input.workers),say=(code:string,values:Record<string,string|number>={})=>describeVerdictV1(code,{origin:input.origin,builder,source:input.sourceDigest,...values});
 if(builder!==input.origin)return {published:false,reason:"not-builder",text:say("not-builder"),owners:0};
 const context=await fleetFetchSettleV1(input.context);
 if(context.storeRoot===undefined)return {published:false,reason:"no-store",text:say("no-store"),owners:0};
 const halves=listHalvesV1(input.root,input.format,input.registryDigest);
 if(halves.length===0)return {published:false,reason:"nothing",text:say("no-store"),owners:0};
 let done=0;
 for(const half of halves){
  input.signal?.throwIfAborted();
  await fleetBlobPublishBytesV1(context,new TextEncoder().encode(half.body));
  try{if(!statSync(fleetBlobStorePathV1(context.storeRoot,half.recordSha)).isFile())throw Error("missing");}catch{return {published:false,reason:"blob",text:say("no-store"),owners:done};}
  input.progress?.(++done,halves.length);
 }
 input.signal?.throwIfAborted();
 const seal=sealPlanV1({format:input.format,sourceDigest:input.sourceDigest,registryDigest:input.registryDigest,membershipDigest:input.membershipDigest,owners:halves.map(({owner,question,recordSha})=>({owner,question,recordSha}))});
 const directory=planReceiptDirectoryV1(context.storeRoot,input.format),name=`${String(context.now()).padStart(13,"0")}-${seal.planDigest.slice(0,16)}.json`,temporary=join(directory,`.${name}.${randomBytes(6).toString("hex")}.tmp`);
 mkdirSync(directory,{recursive:true});
 try{writeFileSync(temporary,JSON.stringify(seal)+"\n",{flag:"wx"});renameSync(temporary,join(directory,name));}catch(error){rmSync(temporary,{force:true});throw error;}
 for(const old of receiptsOf(context.storeRoot,input.format).slice(KEEP))rmSync(join(directory,old),{force:true});
 return {published:true,text:say("seal-published",{owners:halves.length}),owners:halves.length};
}

const sealed=new Map<string,PlanSealV1|undefined>();
/** 🔎️ The newest receipt of the fleet that verifies for this format and registry (its digest over its rows, its names), never the first one read. */
export function newestFleetSealV1(context:FleetFetchContextV1,format:string,registryDigest:string):PlanSealV1|undefined{
 if(context.storeRoot===undefined)return undefined;
 for(const name of receiptsOf(context.storeRoot,format)){
  try{
   const path=join(planReceiptDirectoryV1(context.storeRoot,format),name);
   if(statSync(path).size>MAXIMUM_RECEIPT_BYTES)continue;
   const answer=verifySealV1(JSON.parse(readFileSync(path,"utf8")),{format,registryDigest});
   if(answer.kind==="hit")return answer.seal;
  }catch{}
 }
 return undefined;
}

/** 📥️ Fetches the one half a worker is missing from the fleet when the newest seal names it: the body comes from the store or the remote cache by its hash, is checked against the hash of the seal and installed; the caller then adopts it through the live checks. */
export async function fetchFleetHalfV1(input:{context:FleetFetchContextV1;root:string;format:string;registryDigest:string;owner:string;half:string;question:string;signal?:AbortSignal}):Promise<{kind:"fetched"|"miss";reason?:string;text:string}>{
 input.signal?.throwIfAborted();
 const key=input.context.storeRoot+"\0"+input.format+"\0"+input.registryDigest;
 if(!sealed.has(key))sealed.set(key,newestFleetSealV1(input.context,input.format,input.registryDigest));
 const seal=sealed.get(key),row=seal?.owners.find(entry=>entry.owner===input.owner&&entry.question===input.question),values={owner:input.owner,half:input.half};
 if(seal===undefined||row===undefined)return {kind:"miss",reason:"seal-absent",text:describeVerdictV1("seal-absent",{source:"fleet"})};
 const bytes=await fleetBlobBytesV1(input.context,row.recordSha,64*1048576);
 input.signal?.throwIfAborted();
 if(bytes===undefined)return {kind:"miss",reason:"record-missing",text:describeVerdictV1("record-missing",values)};
 if(!installHalfBodyV1(input.root,row,new TextDecoder().decode(bytes)))return {kind:"miss",reason:"corrupt",text:describeVerdictV1("corrupt",values)};
 return {kind:"fetched",text:describeVerdictV1("record-fetched",values)};
}
/** 🧹️ Forgets the seals this process read (a test seam and the end of a settle round). */
export function forgetFleetSealsV1():void{sealed.clear();}

let lastPublishAt=0;
/** 🏗️ The capacity rows of the fleet workers from the `workers.rows` of `repo fleet status --json`: origin, total and available memory, and the liveness, where a ready worker whose tree verdict is `retired` (its checkout is out of the fleet, it still runs offloaded jobs) is `execute-only`. */
export function workerRowsV1(rows:readonly {origin:string;liveness:string;tree?:string|null;totalMegabytes?:number|null;availableMegabytes?:number|null}[]):BuilderWorkerV1[]{
 return rows.map(row=>({origin:row.origin,liveness:row.liveness==="ready"&&row.tree==="retired"?"execute-only":row.liveness,...typeof row.totalMegabytes==="number"?{totalMegabytes:row.totalMegabytes}:{},...typeof row.availableMegabytes==="number"?{availableMegabytes:row.availableMegabytes}:{}}));
}
/** 🏗️ The capacity rows of the fleet workers as `repo fleet status --json` reports them; an unreadable answer is no worker, so the fallback builder decides. */
export function readFleetWorkersV1(root:string):BuilderWorkerV1[]{
 try{
  const run=spawnSync("repo",["fleet","status","--json"],{cwd:root,env:process.env,encoding:"utf8",timeout:30_000,maxBuffer:64*1048576});
  const text=run.stdout??"",value=JSON.parse(text.slice(text.indexOf("{"))) as {workers?:{rows?:Parameters<typeof workerRowsV1>[0]}};
  return workerRowsV1(value.workers?.rows??[]);
 }catch{return [];}
}
/** 🏷️ The origin of this machine in the group (`.cache/f/machine.json`), undefined without one. */
export function readOriginV1(root:string):string|undefined{try{return (JSON.parse(readFileSync(join(root,".cache","f","machine.json"),"utf8")) as {originId?:string}).originId;}catch{return undefined;}}
/** 🚀️ What a finished read does for the fleet: at most every ten minutes of a process, the builder publishes the plan its machine holds for this format and registry; any other worker, or any failure, does nothing and says nothing to the read. */
export async function publishAfterReadV1(input:{workspace:string;root:string;format:string;registryDigest:string;scope:string;signal?:AbortSignal}):Promise<{published:boolean;text?:string}>{
 try{
  const now=Date.now(),origin=readOriginV1(input.workspace);
  if(origin===undefined||now-lastPublishAt<600_000)return {published:false};
  lastPublishAt=now;
  const answer=await publishSealedPlanV1({context:fleetFetchContextV1(process.env,input.workspace),root:input.root,format:input.format,registryDigest:input.registryDigest,sourceDigest:input.scope,membershipDigest:input.scope,origin,workers:readFleetWorkersV1(input.workspace),...input.signal===undefined?{}:{signal:input.signal}});
  return {published:answer.published,text:answer.text};
 }catch{return {published:false};}
}
