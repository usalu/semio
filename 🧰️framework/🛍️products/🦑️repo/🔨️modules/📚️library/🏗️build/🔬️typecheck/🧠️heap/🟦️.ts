import {totalmem} from "node:os";
import policy from "../🔣️.json" with {type:"json"};

/** 🧠️ The old-space heap the compiler may use in megabytes: the declared maximum, cut to the declared share of the host memory, never below the declared minimum.
 * @see ../🧬️schema/🔣️.json */
export function typecheckHeapMegabytesV1(limits:Readonly<typeof policy>=policy,hostMegabytes:number=Math.floor(totalmem()/1048576)):number{
 const heap=limits.compiler.heap;
 return Math.max(heap.minimumMegabytes,Math.min(heap.maximumMegabytes,Math.floor(hostMegabytes*heap.hostShare)));
}

/** 🪢️ The `NODE_OPTIONS` of a compiler process under a heap ceiling: a heap limit that is already there is lowered to the ceiling, never raised, and one is added when there is none. Only a Node.js runtime honours it; under Bun the reservation is enforced by the host warden alone.
 * @see ../🛂️capacity/🧪️tests/🔣️.json */
export function typecheckHeapOptionsV1(options:string,ceilingMegabytes:number):string{
 const limit=/--max-old-space-size[= ](\d+)/gu;
 return limit.test(options)?options.replace(limit,(_,megabytes:string)=>`--max-old-space-size=${Math.min(Number(megabytes),ceilingMegabytes)}`):`${options} --max-old-space-size=${ceilingMegabytes}`.trim();
}
