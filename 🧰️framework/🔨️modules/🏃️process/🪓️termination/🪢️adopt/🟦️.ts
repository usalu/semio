import {lowerBuildChildV1,realBuildPriorityPortsV1} from "../../🪜️priority/🟦️.ts";
import {reapWithParentV1} from "../🧹️reaper/🟦️.ts";

/** 🪢️ Adopts one owned child: it runs in the build class (background, so builds never starve sshd, the gate or a status verb) and is registered with the sentinel that stops its tree when this process ends. Every spawner of owned children calls this once, right after the spawn; returns the function that unregisters the child. */
export function adoptOwnedChildV1(pid:number|undefined):()=>void{
 if(pid!==undefined&&Number.isSafeInteger(pid)&&pid>0)lowerBuildChildV1(realBuildPriorityPortsV1(pid));
 return reapWithParentV1(pid);
}
