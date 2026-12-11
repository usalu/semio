import {totalmem} from "node:os";
import policy from "../🔣️.json" with {type:"json"};

/** 🧠️ The old-space heap the compiler may use in megabytes: the declared maximum, cut to the declared share of the host memory, never below the declared minimum.
 * @see ../🧬️schema/🔣️.json */
export function typecheckHeapMegabytesV1(limits:Readonly<typeof policy>=policy,hostMegabytes:number=Math.floor(totalmem()/1048576)):number{
 const heap=limits.compiler.heap;
 return Math.max(heap.minimumMegabytes,Math.min(heap.maximumMegabytes,Math.floor(hostMegabytes*heap.hostShare)));
}

