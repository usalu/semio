import {randomBytes} from "node:crypto";
import {repositoryCacheBudgetV1,repositoryPartitionBornV1,repositoryPartitionDrainMillisecondsV1,type RepositoryCachePartitionIdV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import {machineHostReserveV1,machinePolicyV1} from "../../../⚡️caching/💾️storage/🧾️ledger/🎚️machine/🟦️.ts";
import {machineHostTotalBytesV1} from "../🏃️runner/🟦️.ts";
import {acquireQueuedResourceLease,checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🚰️ One image the drain looks at: whether it is born and the bound in milliseconds of the queued exclusive turn that retires it now (0 when the host is not below its reserve or the retirement returns no blocks). */
export type ImageDrainImageV1=Readonly<{partition:string;born:boolean;drainMilliseconds:number}>;
/** 🎟️ One queued exclusive turn the drain takes: the image and the longest wait. */
export type ImageDrainStepV1=Readonly<{partition:string;waitMilliseconds:number}>;
/** 🧾️ What became of one step: `drained` (the turn came, no command holds the image any more) or `busy` (the bound ended first). */
export type ImageDrainOutcomeV1=Exclude<(typeof schema.definitions.Outcome.enum)[number],"absent">;
/** 🔌️ What the drain needs from the machine, replaceable by a fixture. */
export type ImageDrainPortsV1=Readonly<{images():readonly ImageDrainImageV1[];queue(step:ImageDrainStepV1):Promise<ImageDrainOutcomeV1>}>;

/** 📋️ The turns to queue, in the order of the rule: every image that is born and has a drain bound above zero. Pure and language-agnostic; the Python oracle of the tests agrees.
 * @see ./🧬️schema/🔣️.json (`Rule`) */
export function imageDrainPlanV1(images:readonly ImageDrainImageV1[]):readonly ImageDrainStepV1[]{
 const order:readonly string[]=schema.definitions.Rule.const.partitions;
 return order.flatMap(partition=>images.filter(image=>image.partition===partition&&image.born&&image.drainMilliseconds>0).map(image=>({partition,waitMilliseconds:image.drainMilliseconds})));
}

/** 🗣️ The answer of the drain in English and German, one line per step, or one line when no image needs a drain.
 * @see ./🧬️schema/🔣️.json (`Case.lines`) */
export function imageDrainLinesV1(rows:readonly Readonly<{partition:string;waitMilliseconds:number;outcome:ImageDrainOutcomeV1}>[]):readonly string[]{
 if(rows.length===0)return["No image needs a drain: the host is not below its free-space reserve / Kein Image muss abgewartet werden: der Host liegt nicht unter seiner Reserve an freiem Platz"];
 return rows.map(row=>row.outcome==="drained"
  ?"Image "+row.partition+" drained: no command holds it any more / Image "+row.partition+" abgewartet: kein Befehl hält es mehr"
  :"Image "+row.partition+" still busy after "+Math.round(row.waitMilliseconds/1000)+" s: the running commands did not finish within the drain bound / Image "+row.partition+" nach "+Math.round(row.waitMilliseconds/1000)+" s weiterhin belegt: die laufenden Befehle wurden innerhalb der Wartegrenze nicht fertig");
}

/** 🏭️ The real ports: the born images of the four retirable partitions with their drain bound under the host reserve, and a queued exclusive turn on the fixed image that is released at once.
 * @see ../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts (`repositoryPartitionDrainMillisecondsV1`) */
export function realImageDrainPortsV1(root:string,control:ResourceLeaseControl):ImageDrainPortsV1{
 const reserve=machineHostReserveV1(machinePolicyV1(),machineHostTotalBytesV1(root)),partitions=repositoryCacheBudgetV1(root).partitions,leaseDirectory=repositoryLeaseDirectoryV1(root);
 return{
  images:()=>(schema.definitions.Rule.const.partitions as readonly RepositoryCachePartitionIdV1[]).map(partition=>({partition,born:repositoryPartitionBornV1(root,partition),drainMilliseconds:repositoryPartitionDrainMillisecondsV1(root,partition,reserve)})),
  queue:async step=>{
   try{
    const lease=await acquireQueuedResourceLease({directory:leaseDirectory,resource:"native-fixed-image:"+partitions[step.partition as RepositoryCachePartitionIdV1].directory,mode:"exclusive",owner:randomBytes(12).toString("hex"),signal:control.signal,control,timeoutMs:step.waitMilliseconds,yielding:false});
    lease.release();
    return "drained";
   }catch(error){
    checkResourceLeaseControl(control);
    if(!/timed out/iu.test(String((error as Error)?.message)))throw error;
    return "busy";
   }
  },
 };
}

/** 🚰️ Drives the drain of the cache images (`repo cache gc --image-drain`): queues the exclusive turn of every image that must give its host blocks back, one after the other with progress through the cancellable control, and answers one bilingual line per image. The collection that retires the image takes its own turn afterwards.
 * @see ./🧬️schema/🔣️.json (`Rule`)
 * @see ./🧪️tests/🟦️.ts */
export async function driveImageDrainV1(root:string,control:ResourceLeaseControl,ports:ImageDrainPortsV1=realImageDrainPortsV1(root,control)):Promise<string>{
 const rows:{partition:string;waitMilliseconds:number;outcome:ImageDrainOutcomeV1}[]=[];
 for(const step of imageDrainPlanV1(ports.images())){
  control.signal.throwIfAborted();
  rows.push({...step,outcome:await ports.queue(step)});
 }
 return imageDrainLinesV1(rows).join("\n");
}