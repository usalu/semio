/** 🎟️ One pass through a drain mark for one named job: a row of the marks file that holds the digest of a token, honoured once by the scheduler for the remote operation that carries the token, while the mark stays for everybody else. The drain command (`../⌨️command`) writes the row, the scheduler uses it up.
 * @see ./🧬️schema/🔣️.json, ./🧪️tests/🟦️.ts */
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readdirSync,readFileSync,renameSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import type {RemoteCacheLanguageV1} from "../../../../🌐️remote-cache/⌨️command/🟦️.ts";
import {remoteExecutionCoordinatorV1} from "../../../🌡️load/🟦️.ts";
import {REMOTE_OPERATION_PROPERTY_V1} from "../../../🚀️offload/🛰️remote-operation/📐️policy/🟦️.ts";
import {OFFLOAD_POLICY_V1} from "../../../🚀️offload/📐️policy/🟦️.ts";
import type {RemoteExecutionPropertyV1} from "../../../🟦️.ts";
import type {PlacementAssignmentV1,PlacementOperationV1,PlacementWorkerV1} from "../../⚖️placement/🟦️.ts";
import type {SchedulerDrainV1} from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const SCHEDULER_DRAIN_PASS_V1=schema.definitions.Policy.const;

const TOKEN=new RegExp(`^[0-9a-f]{${SCHEDULER_DRAIN_PASS_V1.tokenBytes*2}}$`,"u");
const MARK=new RegExp(`^${SCHEDULER_DRAIN_PASS_V1.prefix.replace(".","\\.")}(.+)\\.([0-9a-f]{${SCHEDULER_DRAIN_PASS_V1.digestCharacters}})$`,"u");

/** 💬️ One sentence of the pass texts. */
export function schedulerDrainPassTextV1(language:RemoteCacheLanguageV1,key:keyof typeof schema.texts,variables:Readonly<Record<string,string|number>>={}):string{
 return schema.texts[key][language].replace(/\{([a-z]+)\}/gu,(_,name:string)=>String(variables[name]??"?"));
}

/** 🗣️ A sentence about passes in both languages. */
export const schedulerDrainPassBothV1=(key:keyof typeof schema.texts,variables:Readonly<Record<string,string|number>>={}):string=>`${schedulerDrainPassTextV1("en",key,variables)} / ${schedulerDrainPassTextV1("de",key,variables)}`;

/** 🔏️ What is kept of a token. */
export const schedulerDrainPassDigestV1=(token:string):string=>createHash("sha256").update(token).digest("hex").slice(0,SCHEDULER_DRAIN_PASS_V1.digestCharacters);

/** 🏷️ The name of the row of a pass. */
export const schedulerDrainPassMarkV1=(origin:string,digest:string):string=>`${SCHEDULER_DRAIN_PASS_V1.prefix}${origin}.${digest}`;

/** 🏷️ The machine and the digest of a row of a pass, `undefined` for every other row. */
export const schedulerDrainPassOfMarkV1=(mark:string):Readonly<{origin:string;digest:string}>|undefined=>{const found=MARK.exec(mark);return found===null?undefined:{origin:found[1]!,digest:found[2]!};};

/** ⚖️ The row of the pass of `digest` for `origin` that holds at `nowMs`: only beside the machine's own mark, not older than it, not past its end and not longer than a pass may be. */
export function schedulerDrainPassHoldingV1(marks:ReadonlyMap<string,SchedulerDrainV1>,origin:string,digest:string,nowMs:number):SchedulerDrainV1|undefined{
 const mark=marks.get(origin),pass=marks.get(schedulerDrainPassMarkV1(origin,digest));
 return mark===undefined||pass===undefined||pass.setAtMs<mark.setAtMs||pass.untilMs-pass.setAtMs>SCHEDULER_DRAIN_PASS_V1.maximumSeconds*1000||Math.min(pass.untilMs,mark.untilMs)<=nowMs?undefined:pass;
}

/** 🧹️ A platform as the scheduler keeps it: without the token, whose digest alone it remembers, so no record, journal or status holds it. */
export function schedulerDrainPassTakenV1(platform:readonly RemoteExecutionPropertyV1[]):Readonly<{platform:RemoteExecutionPropertyV1[];digest?:string}>{
 const token=platform.find(row=>row.name===SCHEDULER_DRAIN_PASS_V1.property)?.value,rest=platform.filter(row=>row.name!==SCHEDULER_DRAIN_PASS_V1.property).map(row=>({name:row.name,value:row.value}));
 return token===undefined||!TOKEN.test(token)?{platform:rest}:{platform:rest,digest:schedulerDrainPassDigestV1(token)};
}

/** 🎒️ The platform a requester sends: with the token of its environment when the request is tied to a machine, else unchanged. */
export function schedulerDrainPassCarriedV1(platform:readonly RemoteExecutionPropertyV1[],environment:Readonly<Record<string,string|undefined>>,pin:string|undefined):readonly RemoteExecutionPropertyV1[]{
 const token=environment[SCHEDULER_DRAIN_PASS_V1.environment];
 return pin===undefined||token===undefined||!TOKEN.test(token)?platform:[...platform,{name:SCHEDULER_DRAIN_PASS_V1.property,value:token}].sort((left,right)=>left.name<right.name?-1:left.name>right.name?1:0);
}

/** 🛂️ The properties a worker registers with: what it offers and that it reads a pass as a control property. */
export const schedulerDrainPassWorkerV1=(properties:readonly RemoteExecutionPropertyV1[]):readonly RemoteExecutionPropertyV1[]=>properties.length>=SCHEDULER_DRAIN_PASS_V1.maximumWorkerProperties?properties:[...properties,SCHEDULER_DRAIN_PASS_V1.workerProperty];

const reads=(properties:readonly RemoteExecutionPropertyV1[]):boolean=>properties.some(row=>row.name===SCHEDULER_DRAIN_PASS_V1.workerProperty.name&&row.value===SCHEDULER_DRAIN_PASS_V1.workerProperty.value);
const keyOf=(worker:Readonly<{origin:string;name:string}>):string=>worker.origin===""?worker.name:worker.origin;

/** 📒️ What the scheduler keeps of passes beside the marks: which were used, and which workers read them. */
export type SchedulerDrainPassLedgerV1=Readonly<{
 used:(digest:string)=>boolean;
 use:(digest:string,row:Readonly<{origin:string;operation:string;reason:string;setBy:string;atMs:number}>)=>boolean;
 busy:(origin:string,running:ReadonlySet<string>)=>boolean;
 reading:(origins:readonly string[])=>void;
}>;

/** 📁️ The folder of the ledger of a marks file. */
export const schedulerDrainPassFolderV1=(marksPath:string):string=>marksPath.replace(/\.json$/u,"")+SCHEDULER_DRAIN_PASS_V1.ledgerSuffix;

/** 📒️ The ledger on disk: a used pass is a file named by its digest, created exclusively, so one use wins across processes and restarts; a use that cannot be written is no use. `writer` is the pid of the scheduler. */
export function schedulerDrainPassLedgerV1(marksPath:string,writer:number=process.pid):SchedulerDrainPassLedgerV1{
 const folder=schedulerDrainPassFolderV1(marksPath),readers=join(folder,SCHEDULER_DRAIN_PASS_V1.readers);
 let said="";
 const reading=(origins:readonly string[]):void=>{
  const text=JSON.stringify({version:1,pid:writer,workers:[...new Set(origins)].sort()});
  if(text===said)return;
  try{mkdirSync(folder,{recursive:true});writeFileSync(`${readers}.${writer}.tmp`,text);renameSync(`${readers}.${writer}.tmp`,readers);said=text;}catch{}
 };
 reading([]);
 return {
  used:digest=>existsSync(join(folder,digest)),
  use:(digest,row)=>{try{mkdirSync(folder,{recursive:true});writeFileSync(join(folder,digest),JSON.stringify(row),{flag:"wx"});return true;}catch{return false;}},
  busy:(origin,running)=>{try{return readdirSync(folder).filter(name=>/^[0-9a-f]+$/u.test(name)).some(name=>{const row=JSON.parse(readFileSync(join(folder,name),"utf8")) as {origin:string;operation:string};return row.origin===origin&&running.has(row.operation);});}catch{return true;}},
  reading,
 };
}

/** 👀️ Whether a living scheduler and the worker of `origin` read passes, as the ledger says. */
export function schedulerDrainPassReadV1(marksPath:string,origin:string):boolean{
 try{
  const row=JSON.parse(readFileSync(join(schedulerDrainPassFolderV1(marksPath),SCHEDULER_DRAIN_PASS_V1.readers),"utf8")) as {pid:number;workers:readonly string[]};
  if(!row.workers.includes(origin))return false;
  try{process.kill(row.pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}
 }catch{return false;}
}

/** 🧾️ What a pass is judged on: an operation of the scheduler with the digest of the token it carried. */
export type SchedulerDrainPassOperationV1=Readonly<{id:string;platform:readonly RemoteExecutionPropertyV1[];submittedBy?:string;passDigest?:string}>;

/** 🎟️ The passes as the scheduler follows them; without a ledger none counts. `leaving` is that a worker also drains for a cause of its own, `running` the operations that execute now. */
export class SchedulerDrainPassesV1{
 private readonly options:Readonly<{ledger?:SchedulerDrainPassLedgerV1;marks:(nowMs:number)=>ReadonlyMap<string,SchedulerDrainV1>|undefined;leaving:(workerId:string)=>boolean;running:()=>ReadonlySet<string>;now:()=>number}>;
 constructor(options:SchedulerDrainPassesV1["options"]){this.options=options;}

 /** 📇️ Notes the registered workers that read passes. */
 seen(registrations:readonly Readonly<{origin:string;name:string;properties:readonly RemoteExecutionPropertyV1[]}>[]):void{this.options.ledger?.reading(registrations.filter(row=>reads(row.properties)).map(keyOf));}

 private holding(operation:SchedulerDrainPassOperationV1,origin:string):SchedulerDrainV1|undefined{
  const {ledger,marks,now}=this.options,digest=operation.passDigest;
  if(ledger===undefined||digest===undefined||operation.submittedBy===undefined||!remoteExecutionCoordinatorV1(operation.submittedBy))return undefined;
  if(!operation.platform.some(row=>row.name===REMOTE_OPERATION_PROPERTY_V1)||operation.platform.find(row=>row.name===OFFLOAD_POLICY_V1.property.pin)?.value!==origin)return undefined;
  const rows=marks(now()),row=rows===undefined?undefined:schedulerDrainPassHoldingV1(rows,origin,digest,now());
  return row===undefined||ledger.used(digest)?undefined:row;
 }

 /** 👓️ The worker as this operation sees it: its mark lifted when the pass of the operation names it, else the same object. */
 view<W extends PlacementWorkerV1>(operation:SchedulerDrainPassOperationV1,worker:W):W{
  if(worker.drained===undefined||!reads(worker.properties)||this.options.leaving(worker.id))return worker;
  const origin=keyOf(worker);
  if(this.holding(operation,origin)===undefined||this.options.ledger!.busy(origin,this.options.running()))return worker;
  const {drained:_,...rest}=worker;
  return {...rest,draining:false} as unknown as W;
 }

 /** ✂️ Uses the pass up, before the job is handed over; the row it used, `undefined` when there is none to use. */
 use(operation:SchedulerDrainPassOperationV1,origin:string):SchedulerDrainV1|undefined{
  const row=this.holding(operation,origin);
  return row!==undefined&&this.options.ledger!.use(operation.passDigest!,{origin,operation:operation.id,reason:row.reason,setBy:row.setBy,atMs:this.options.now()})?row:undefined;
 }

 /** 🗺️ The dispatch plan with passes: each job a pass lets through is planned alone against its one machine, one per machine, and marked `pass`; the rest is planned as before, with those machines taken. */
 plan<O extends SchedulerDrainPassOperationV1,W extends PlacementWorkerV1>(waiting:readonly O[],workers:readonly W[],viewOf:(operation:O)=>PlacementOperationV1,planned:(queue:readonly PlacementOperationV1[],workers:readonly W[])=>readonly PlacementAssignmentV1[]):readonly (PlacementAssignmentV1&Readonly<{pass?:true}>)[]{
  const taken=new Set<string>(),passing=new Set<string>(),passed:(PlacementAssignmentV1&Readonly<{pass:true}>)[]=[];
  for(const operation of waiting)for(const worker of operation.passDigest===undefined?[]:workers){
   const lifted=this.view(operation,worker);
   if(lifted===worker)continue;
   passing.add(operation.id);
   if(taken.has(worker.id))continue;
   for(const step of planned([viewOf(operation)],[lifted])){taken.add(step.worker);passed.push({...step,pass:true});}
  }
  return [...passed,...planned(waiting.filter(operation=>!passing.has(operation.id)).map(viewOf),workers.map(worker=>taken.has(worker.id)?{...worker,waiting:false}:worker))];
 }
}
