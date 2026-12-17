import {isCompileProgramV1,lowerBuildChildV1,realBuildPriorityPortsV1} from "../../🪜️priority/🟦️.ts";
import {reapWithParentV1} from "../🧹️reaper/🟦️.ts";

/** 🪢️ Adopts one owned child: a compiler or linker (`command`, see `🪜️priority`) runs in the build class (background, so builds never starve sshd, the gate or a status verb), every other child keeps the class of its parent, because a demoted door or build child starves under load while it holds its grants; the child is registered with the sentinel that stops its tree when this process ends. Every spawner of owned children calls this once, right after the spawn; returns the function that unregisters the child. */
export function adoptOwnedChildV1(pid:number|undefined,command?:string):()=>void{
 if(pid!==undefined&&Number.isSafeInteger(pid)&&pid>0&&isCompileProgramV1(command))lowerBuildChildV1(realBuildPriorityPortsV1(pid));
 return reapWithParentV1(pid);
}
