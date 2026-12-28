import {SLICE_RECYCLE_POLICY_V1,sliceRecycleCarriedV1,sliceRecycleDecisionV1,sliceRecycleErrorV1} from "../../../🧠️memory/♻️recycle/🟨️.mjs";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** ♻️ The declared pace of the owner recycle: the schema file is the single source.
 * @see ./🧬️schema/🔣️.json */
export const OWNER_RECYCLE_POLICY_V1=Object.freeze({...schema.$defs.Policy.const});

type EnvironmentV1=Readonly<Record<string,string|undefined>>;
type OwnerRecyclePortsV1=Readonly<{environment?:EnvironmentV1;heapBytes:()=>number;flush:()=>boolean;owners?:()=>number}>;

/** 🤝 Hands the read of a large closure to a fresh worker between two owners: every `everyOwners` completed owners (and never before `minimumOwners`) it measures the live heap and, when the recycle decision says the worker is above its threshold, flushes the owner checkpoint (the fresh worker takes the finished owners from it instead of observing them again) and throws the recycle handover the worker reports to its pool. A fresh worker whose first measurement is not smaller than the handover that created it (`futileBasisPoints`: restoring the finished owners is as heavy as observing them) never hands over again, so a read costs at most the declared recycles. Never without a checkpoint to flush: `flush` answers whether everything the owners finished is durable, and a handover that would make the fresh worker observe a finished owner again (an owner too large for the checkpoint, a record that was dropped) is refused: the worker stays, because the fresh one would need the same heap for the same scan again.
 * @see ../../../🧠️memory/♻️recycle/🟨️.mjs
 * @see ./🧪️tests/🟦️.ts */
export function createOwnerRecycleV1(ports:OwnerRecyclePortsV1,policy=OWNER_RECYCLE_POLICY_V1){
 const environment=ports.environment??process.env,enabled=Number(environment[SLICE_RECYCLE_POLICY_V1.heapEnvironment])>0,carried=sliceRecycleCarriedV1(environment),open={...carried,heapMegabytes:0};
 let completed=0,futile=false,measured=false;
 return Object.freeze({
  afterOwner():void{
   completed++;
   if(!enabled||futile||completed<policy.minimumOwners||completed%policy.everyOwners!==0)return;
   const heapBytes=ports.heapBytes();
   if(!measured){
    measured=true;
    if(carried.recycles>0&&carried.heapMegabytes>0&&Math.round(heapBytes/1048576)*10000>=carried.heapMegabytes*SLICE_RECYCLE_POLICY_V1.futileBasisPoints){futile=true;return;}
   }
   const decision=sliceRecycleDecisionV1({environment,heapBytes,kept:0,evicted:0,carried:open});
   if(decision===undefined)return;
   if(!ports.flush())return;
   throw sliceRecycleErrorV1({decision,round:0,passes:0,owners:ports.owners?.()??completed,carried});
  },
 });
}

/** 💾 Makes every holder of the owner progress (the owner checkpoint, the vouch ledger) durable, each on its own with a final flush, so one failing holder never keeps another from landing; answers how many landed.
 * @see ./🧪️tests/🟨️flush/🟦️.ts */
export function flushOwnerProgressV1(holders:readonly (Readonly<{flush:(final?:boolean)=>void}>|undefined)[]):number{
 let landed=0;
 for(const holder of holders){if(holder===undefined)continue;try{holder.flush(true);landed++;}catch{}}
 return landed;
}

type InventoryHandoverPortsV1=Readonly<{environment?:EnvironmentV1;heapBytes:()=>number;durable:()=>boolean;owners:number}>;

/** 🚪️ Hands the read to a fresh worker once, between the inventory of the tree and the owners round: everything the inventory worker holds (observation rows, string pools, restored owner facts) is dead weight for the owners round, which restarts from the published admission memo and the owner checkpoints. Only when `durable` proves that the memo is on disk (a worker that cannot be replaced by a lighter one never hands over, as everywhere in the recycle protocol), and never when the fresh worker is not smaller than its predecessor.
 * @see ../../../🧠️memory/♻️recycle/🟨️.mjs
 * @see ./🧪️tests/🟦️.ts */
export function inventoryHandoverV1(ports:InventoryHandoverPortsV1):void{
 const environment=ports.environment??process.env,carried=sliceRecycleCarriedV1(environment);
 if(carried.inventoryHandedOver===true||!(Number(environment[SLICE_RECYCLE_POLICY_V1.heapEnvironment])>0)||!ports.durable())return;
 const decision=sliceRecycleDecisionV1({environment,heapBytes:ports.heapBytes(),kept:0,evicted:0,carried});
 if(decision===undefined)return;
 throw sliceRecycleErrorV1({decision,round:0,passes:0,owners:ports.owners,carried:{...carried,inventoryHandedOver:true}});
}
