/** 👶️ One real `repo land` process on a small tree: the real command, flow, merge, overlay, locks, apply, records and rollback; only the type check, the tests, the Rust gate and the latency check answer green without work. `SEMIO_LAND_E2E_HANG` names where it waits after writing the file `reached`: `gate` (in the type check, until cancelled) or `apply` (blocking, between two written files). Usage: bun 👶️land.ts <directory> <word>... */
import {existsSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {readLandPolicyV1,type LandPolicyV1} from "../../🟦️.ts";
import {runLandCliV1} from "../../⌨️command/🟦️.ts";

const [directory,...words]=process.argv.slice(2) as [string,...string[]],root=join(directory,"live"),hang=process.env.SEMIO_LAND_E2E_HANG,policy=readLandPolicyV1();
const limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],locks:{...policy.locks,root:"locks",waitMilliseconds:2000,pollMilliseconds:5},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,roots:["lib"],rustRoots:[],links:["node_modules"],inputs:[],mirrors:{}},gates:{...policy.gates,affected:false}} as unknown as LandPolicyV1;
const green=async()=>({passed:true,lines:[] as string[]}),reached=()=>writeFileSync(join(directory,"reached"),"");
const typecheck=async(_overlay:string,_paths:readonly string[],_language:unknown,signal?:AbortSignal)=>{
 if(hang==="gate"){reached();await new Promise<void>((_done,failed)=>{const keep=setInterval(()=>{},1000);signal?.addEventListener("abort",()=>{clearInterval(keep);failed(signal.reason);},{once:true});});}
 return green();
};
let writes=0;
const before=({phase}:Readonly<{phase:string}>)=>{
 if(hang!=="apply"||phase!=="rename"||++writes!==2)return;
 reached();
 const wait=new Int32Array(new SharedArrayBuffer(4)),deadline=Date.now()+20000;
 while(!existsSync(join(directory,"go"))&&Date.now()<deadline)Atomics.wait(wait,0,0,10);
};
process.exit(await runLandCliV1(root,[...words,"--language","en"],process.env,line=>console.log(line),{directory,policy:limits,notice:line=>console.error(line),run:{cacheDirectory:join(directory,"cache"),running:async()=>[],healthy:async()=>{},liveGaps:async()=>[],bench:green,typecheck,tests:green,rust:green,apply:{before}}}));
