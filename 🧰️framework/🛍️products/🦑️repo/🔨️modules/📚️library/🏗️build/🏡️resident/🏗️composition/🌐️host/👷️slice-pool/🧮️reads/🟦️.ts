import {hostFloorMegabytesV1,readHostCapacityPolicyV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import buildPolicy from "../../../../../🔣️policy.json" with {type:"json"};
import {sliceConcurrencyV1} from "../🧱️limit/🟨️.mjs";

/** 📏️ What the host and the running reads are when the pool asks how many reads it may run. */
export type SliceReadsHostV1=Readonly<{totalMegabytes:number;availableMegabytes?:number|undefined;heldMegabytes:number;largestMegabytes:number;peakMegabytes:number;unlearnedMegabytes:number;minimumMegabytes:number}>;
/** 🧮️ How many slice reads this host may run at once: one always, a second one (a third and fourth from 24 and 32 GB on) only from memory above the floor of the host capacity gate, so the graph service never starts one where the gate lets nobody else in. The floor is the gate's own function over the gate's own policy.
 * @see ../🧱️limit/🟨️.mjs (`sliceConcurrencyV1`)
 * @see ../../../../🧪️tests/🧮️slice-gate-floor/🟦️.ts */
export function sliceReadsV1(host:SliceReadsHostV1,capacity:unknown=buildPolicy.hostCapacity):number{
 const {totalMegabytes,...rest}=host;
 return sliceConcurrencyV1({...rest,hostMegabytes:totalMegabytes,floorMegabytes:totalMegabytes>0?hostFloorMegabytesV1(readHostCapacityPolicyV1(capacity),{totalMegabytes}):0,maximum:Math.max(2,Math.min(4,Math.floor(totalMegabytes/8192)))});
}

