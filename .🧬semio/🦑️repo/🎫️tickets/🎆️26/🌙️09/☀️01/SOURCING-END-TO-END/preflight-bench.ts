import {readdir} from "node:fs/promises";
import {join,resolve} from "node:path";
import {inspectPlaygroundOverlayDirectoriesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🪟️overlay/📏️preflight/🟦️.ts";
const source=resolve(import.meta.dir,"🗑️generated/preflight-bench"),controller=new AbortController(),control={signal:controller.signal,remainingMilliseconds:()=>30000,publish:async()=>{},yieldContinuation:async()=>{}};
async function serial(path:string):Promise<number>{let count=0;for(const entry of await readdir(path,{withFileTypes:true}))if(entry.isDirectory())count+=1+await serial(join(path,entry.name));return count;}
let start=performance.now();const before=await serial(source),serialMs=performance.now()-start;let count=0;start=performance.now();await inspectPlaygroundOverlayDirectoriesV1(source,source,control,()=>{count++;});const boundedMs=performance.now()-start;if(before!==count||count!==1152)throw Error("Independent directory counts differ");console.log(JSON.stringify({directories:count,serialMs,boundedMs}));
