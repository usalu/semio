import {createPublicKey,verify,type KeyObject} from "node:crypto";
import {availableParallelism} from "node:os";
import {fileURLToPath} from "node:url";
import {isMainThread,parentPort,Worker,workerData} from "node:worker_threads";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🧵️ The numbers of the pool, as authored in `./🧬️schema/🔣️.json`. */
export const FLEET_SIGNATURE_POOL_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});

/** 🧵️ What the pool counted: `workers` that answer now, `batches` and `items` sent to them, `inline` checks made on the calling thread and the largest batch. */
export type FleetSignaturePoolStatsV1=Readonly<{workers:number;batches:number;items:number;inline:number;largestBatch:number}>;

/** 🧵️ Checks the signature of a signed text against a public key: `true` only when the Ed25519 signature (base64url) verifies, `false` for anything else, never a throw. Either inline or on worker threads, with the same verdict.
 * @see ./🧪️tests/🐍️.py */
export interface FleetSignatureCheckerV1{
 check(key:KeyObject,text:string,signature:string):Promise<boolean>;
 stats():FleetSignaturePoolStatsV1;
 close():Promise<void>;
}

const MARK="semio-fleet-signature-pool-v1",POLICY=FLEET_SIGNATURE_POOL_POLICY_V1;

const verdictOf=(key:KeyObject,text:string,signature:string):boolean=>{try{return verify(null,Buffer.from(text),key,Buffer.from(signature,"base64url"));}catch{return false;}};
const encodings=new WeakMap<KeyObject,string>();
const encodingOf=(key:KeyObject):string=>{let encoded=encodings.get(key);if(encoded===undefined){encoded=key.export({type:"spki",format:"der"}).toString("base64url");encodings.set(key,encoded);}return encoded;};

/** 🧵️ How many workers a machine gets: one per `coresPerWorker` cores, between the minimum and the maximum of the policy. */
export const fleetSignatureWorkersOfMachineV1=(cores:number=availableParallelism()):number=>Math.min(POLICY.maximumWorkers,Math.max(POLICY.minimumWorkers,Math.round(cores/POLICY.coresPerWorker)));

/** 🧵️ The checker that verifies on the calling thread: what every test and every process without a pool uses. */
export function createFleetInlineSignatureCheckerV1():FleetSignatureCheckerV1{
 let inline=0;
 return Object.freeze<FleetSignatureCheckerV1>({check:async(key:KeyObject,text:string,signature:string)=>{inline++;return verdictOf(key,text,signature);},stats:()=>({workers:0,batches:0,items:0,inline,largestBatch:0}),close:async()=>{}});
}

type PendingV1={key:KeyObject;text:string;signature:string;resolve:(verdict:boolean)=>void};
type WorkerSlotV1={worker:Worker;ready:boolean;dead:boolean;flying:Map<number,PendingV1[]>};

/** 🧵️ Starts `workers` threads (default: by the cores of the machine; 0 gives the inline checker) that verify signatures in adaptive batches: an idle worker takes what waits at once, a busy one lets the queue grow and takes up to `batchLimit` with its next message. A worker answers only after it has started (until then, and when none could start or all died, the calling thread checks), a batch of a worker that died is checked again on the calling thread, and a queue beyond `maximumPending` is checked on the calling thread too. The workers do not keep the process alive.
 * @see ./🧬️schema/🔣️.json */
export function createFleetSignaturePoolV1(options:Readonly<{workers?:number;batchLimit?:number;inFlightPerWorker?:number;maximumPending?:number}>={}):FleetSignatureCheckerV1{
 const count=options.workers??fleetSignatureWorkersOfMachineV1();
 if(count<=0)return createFleetInlineSignatureCheckerV1();
 const batchLimit=options.batchLimit??POLICY.batchLimit,depth=options.inFlightPerWorker??POLICY.inFlightPerWorker,pendingLimit=options.maximumPending??POLICY.maximumPending;
 const slots:WorkerSlotV1[]=[],queue:PendingV1[]=[];let head=0,sequence=0,batches=0,items=0,inline=0,largest=0,closed=false;
 const settle=(row:PendingV1):void=>row.resolve(verdictOf(row.key,row.text,row.signature));
 const queued=():number=>queue.length-head;
 const compact=():void=>{if(head>1024&&head*2>queue.length){queue.splice(0,head);head=0;}};
 const free=():number=>{let total=0;for(const slot of slots)if(slot.ready&&!slot.dead)total+=depth-slot.flying.size;return total;};
 const pump=():void=>{
  for(let room=free();room>0&&queued()>0;room=free()){
   let target:WorkerSlotV1|undefined;
   for(const slot of slots)if(slot.ready&&!slot.dead&&slot.flying.size<depth&&(target===undefined||slot.flying.size<target.flying.size))target=slot;
   if(target===undefined)return;
   const take=Math.min(batchLimit,Math.max(1,Math.ceil(queued()/room))),rows=queue.slice(head,head+take),flat:string[]=[];
   head+=take;compact();
   for(const row of rows)flat.push(encodingOf(row.key),row.text,row.signature);
   const id=++sequence;target.flying.set(id,rows);batches++;items+=rows.length;largest=Math.max(largest,rows.length);
   try{target.worker.postMessage({id,items:flat});}catch{target.flying.delete(id);for(const row of rows)settle(row);}
  }
 };
 const lose=(slot:WorkerSlotV1):void=>{
  if(slot.dead)return;slot.dead=true;
  for(const rows of slot.flying.values())for(const row of rows)settle(row);
  slot.flying.clear();
  if(!slots.some(other=>!other.dead)){while(queued()>0){settle(queue[head++]!);}compact();}
  else pump();
 };
 for(let index=0;index<count;index++){
  try{
   const worker=new Worker(fileURLToPath(import.meta.url),{workerData:{[MARK]:true,keyCacheLimit:POLICY.keyCacheLimit}}),slot:WorkerSlotV1={worker,ready:false,dead:false,flying:new Map()};
   worker.unref();
   worker.on("message",(message:{ready?:true;id?:number;verdicts?:Uint8Array})=>{
    if(message.ready===true){slot.ready=true;pump();return;}
    const rows=slot.flying.get(message.id!);if(rows===undefined||message.verdicts===undefined)return;
    slot.flying.delete(message.id!);
    for(let at=0;at<rows.length;at++)rows[at]!.resolve(message.verdicts[at]===1);
    pump();
   });
   worker.on("error",()=>lose(slot));
   worker.on("exit",()=>lose(slot));
   slots.push(slot);
  }catch{}
 }
 return Object.freeze<FleetSignatureCheckerV1>({
  check(key:KeyObject,text:string,signature:string):Promise<boolean>{
   if(closed||queued()>=pendingLimit||!slots.some(slot=>slot.ready&&!slot.dead)){inline++;return Promise.resolve(verdictOf(key,text,signature));}
   return new Promise<boolean>(resolve=>{queue.push({key,text,signature,resolve});pump();});
  },
  stats:()=>({workers:slots.filter(slot=>slot.ready&&!slot.dead).length,batches,items,inline,largestBatch:largest}),
  async close():Promise<void>{
   closed=true;
   while(queued()>0)settle(queue[head++]!);
   for(const slot of slots){if(!slot.dead){slot.dead=true;for(const rows of slot.flying.values())for(const row of rows)settle(row);slot.flying.clear();}await slot.worker.terminate().catch(()=>0);}
  },
 });
}

if(!isMainThread&&(workerData as {[MARK]?:boolean}|null)?.[MARK]===true&&parentPort!==null){
 const port=parentPort,limit=(workerData as {keyCacheLimit:number}).keyCacheLimit,keys=new Map<string,KeyObject|null>();
 const keyOf=(encoded:string):KeyObject|null=>{
  let key=keys.get(encoded);
  if(key===undefined){
   if(keys.size>=limit)keys.clear();
   try{key=createPublicKey({key:Buffer.from(encoded,"base64url"),format:"der",type:"spki"});}catch{key=null;}
   keys.set(encoded,key);
  }
  return key;
 };
 port.on("message",(message:{id:number;items:string[]})=>{
  const flat=message.items,verdicts=new Uint8Array(flat.length/3);
  for(let at=0;at<verdicts.length;at++){const key=keyOf(flat[3*at]!);verdicts[at]=key!==null&&verdictOf(key,flat[3*at+1]!,flat[3*at+2]!)?1:0;}
  port.postMessage({id:message.id,verdicts});
 });
 port.postMessage({ready:true});
}
