import{existsSync}from"node:fs";
import{join}from"node:path";
import{HOST_BUDGET_PURPOSES_V1}from"./m24.ts";
import{HostBudgetDeferredV1,readHostBudgetExecutorStateV1,writeHostBudgetExecutorStateV1,type HostBudgetExecutorPortsV1,type HostBudgetStepV1}from"./m5.ts";

/** 🔧️ The operations of the machine the plan's steps turn into: the quiescent retirement of an image (its successor is born by the next opener under the plan; the outcome is the one of the elastic regrow: retired, held by a command, refused by the journal, not due), the in-place growth between stages (`false` when it cannot, `"held"` when a command holds the image), the size recorded for the successor, and the in-place eviction of the planned victims of a purpose (`undefined` when the purpose has no collector yet). */
export type HostBudgetOperationsV1=Readonly<{
 retire(purpose:string,image:string):Promise<"retired"|"held"|"journal"|"skipped">;
 grow(purpose:string,image:string,toBytes:number):Promise<boolean|"held">;
 record(purpose:string,image:string,bytes:number):void;
 evict?:(purpose:string,limits:Readonly<{plannedBytes:number;cycleBytes:number}>)=>Promise<number>|undefined;
}>;

/** 🔌️ Builds the ports of the executor for one machine: the root capability gate (a test runner admits sandboxes only: `allowed` is the one that calls `requireNativeStorageRootCapabilityV1`), the cooldown stamps kept beside the plan, the image state (existing home directory, writers by the lease probe), the machine operations above and the free bytes of the host. Every operation that cannot run now answers `HostBudgetDeferredV1`, every real failure throws. `grow` that cannot run in place records the size and retires the image so that its successor is born at it; `birth` records the planned size for the successor (the next opener births it, the plan caps it); `shrink` and `retire` retire (the successor is born at the plan).
 * @see ../⚙️executor/🟦️.ts */
export function createHostBudgetPortsV1(input:Readonly<{imagesDirectory:string;operations:HostBudgetOperationsV1;stageRunning:()=>boolean;hostFreeBytes:()=>number;allowed:(purpose:string)=>boolean;holders?:(purpose:string,image:string)=>number;linked?:(purpose:string,image:string)=>boolean;nowMs?:()=>number;signal?:AbortSignal;progress?:HostBudgetExecutorPortsV1["progress"]}>):HostBudgetExecutorPortsV1{
 const now=input.nowMs??Date.now,operations=input.operations;
 const retire=async(step:HostBudgetStepV1):Promise<void>=>{
  const outcome=await operations.retire(step.purpose,step.image);
  if(outcome==="held")throw new HostBudgetDeferredV1("held");
  if(outcome==="skipped")throw new HostBudgetDeferredV1("not-due");
  if(outcome==="journal")throw Error("The journal of "+step.image+" does not admit its retirement");
 };
 return{
  nowMs:now,betweenStages:()=>!input.stageRunning(),hostFreeBytes:input.hostFreeBytes,allowed:input.allowed,
  image:(purpose,image)=>{
   const stamp=readHostBudgetExecutorStateV1(input.imagesDirectory)[image],exists=!image.includes("#")&&existsSync(join(input.imagesDirectory,image));
   if(!exists&&stamp===undefined)return undefined;
   return{holders:exists?input.holders?.(purpose,image)??0:0,linked:exists?input.linked?.(purpose,image)??false:false,lastActionAtMs:stamp??null};
  },
  evict:async(purpose,limits)=>{
   const freed=operations.evict?.(purpose,limits);
   if(freed===undefined)throw new HostBudgetDeferredV1("collector-missing");
   return freed;
  },
  apply:async step=>{
   if(step.kind==="birth"){operations.record(step.purpose,step.image,step.toBytes);return;}
   if(step.kind==="grow"){
    const grown=await operations.grow(step.purpose,step.image,step.toBytes);
    if(grown==="held")throw new HostBudgetDeferredV1("held");
    if(grown===true)return;
    operations.record(step.purpose,step.image,step.toBytes);
   }
   await retire(step);
  },
  stamp:(image,atMs)=>writeHostBudgetExecutorStateV1(input.imagesDirectory,{[image]:atMs},atMs),
  ...input.progress===undefined?{}:{progress:input.progress},
  ...input.signal===undefined?{}:{signal:input.signal},
 };
}

/** 🗂️ The partition id of the images a purpose lives in (`r` is `rust`), `undefined` for the store of content-addressed objects, which has no image. */
export function hostBudgetPartitionOfV1(purpose:string):string|undefined{
 const row=HOST_BUDGET_PURPOSES_V1[purpose];
 return row===undefined||row.imageless===true?undefined:row.partition;
}
