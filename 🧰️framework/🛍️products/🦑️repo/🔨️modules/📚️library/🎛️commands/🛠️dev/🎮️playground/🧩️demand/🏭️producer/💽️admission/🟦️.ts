import {withRootCommandCapacityV1,BUILD_HOST_CAPACITY_POLICY_V1} from "../../../../../../🏗️build/🌡️host-capacity/🟦️.ts";
import {stageMemoryBytesV1,type StageMemoryV1,type StageMemoryRequestV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧮️stage-memory/🟦️.ts";
import {requireRetainedBrowserModelV1,type RetainedBrowserModelV1} from "../../../../../../../../../💻️os/🔨️modules/🔌️plugin/📦️model/👓️reading/🟦️.ts";
import {requireRetainedBrowserSourceV1,type RetainedBrowserSourceV1} from "../../../../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🔏️retained-browser/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {componentStageTargetV1} from "../../../../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️component-stage/🟦️.ts";
import {join} from "node:path";

type Scope=Readonly<{invocation:ScriptInvocation;source:RetainedBrowserSourceV1;model:RetainedBrowserModelV1;control:ResourceLeaseControl;component:string}>;
const scopes=new WeakMap<object,Scope>();

/** 🛂️ Checks a stage ledger is backed by the exact live whole-demand grant. */
export function requireRetainedBrowserAdmissionV1(memory:StageMemoryV1,invocation:ScriptInvocation,source:RetainedBrowserSourceV1,model:RetainedBrowserModelV1,control:ResourceLeaseControl):void{
 const scope=scopes.get(memory);if(!scope||scope.invocation!==invocation||scope.source!==source||scope.model!==model)throw Error("Live retained browser admission required");
 const held=requireRetainedBrowserModelV1(model,invocation,control);requireRetainedBrowserSourceV1(source,invocation,control);if(held.source!==source||held.model.intent.pluginId!==scope.component)throw Error("Exact admitted browser model required");
}

/** 🪣️ Holds a separate physical reservation around every operation of one authenticated model demand. */
export async function withRetainedBrowserAdmissionV1<T>(invocation:ScriptInvocation,source:RetainedBrowserSourceV1,model:RetainedBrowserModelV1,control:ResourceLeaseControl,environment:NodeJS.ProcessEnv,body:(memory:StageMemoryV1,environment:Readonly<Record<string,string>>)=>Promise<T>):Promise<T>{
 const held=requireRetainedBrowserModelV1(model,invocation,control),cut=requireRetainedBrowserSourceV1(source,invocation,control),target=componentStageTargetV1(cut.sourceRoot,join(cut.sourceRoot,held.model.intent.cratePath,"Cargo.toml"));
 const extent=held.model.receipt.wasmBytes;if(held.source!==source||!Number.isSafeInteger(extent)||extent<1||typeof body!=="function")throw Error("Exact retained browser demand required");
 const isolated={...environment};delete isolated.SEMIO_HOST_CAPACITY_GRANT;delete isolated.SEMIO_HOST_CAPACITY_PLAN;delete isolated.SEMIO_HOST_CAPACITY_HANDOVER;
 if(!BUILD_HOST_CAPACITY_POLICY_V1.enabled||isolated.SEMIO_HOST_CAPACITY==="off")throw Error("Retained browser demand requires host admission");
 const stages=["transpile","browser"],budget=Math.max(...stages.map(stage=>stageMemoryBytesV1(stage,extent)))+stageMemoryBytesV1("browser",0),megabytes=Math.ceil(budget/1048576);
 return withRootCommandCapacityV1("retained-browser:demand",async(admitted)=>{
  if(!admitted.SEMIO_HOST_CAPACITY_GRANT)throw Error("Separate retained browser grant required");
  let live=true,running=0,peakRunning=0,peakBytes=0,failed=false,failure:unknown;const pending=new Set<Promise<unknown>>();
  const memory:StageMemoryV1=Object.freeze({
   predict(request:StageMemoryRequestV1):number{
    requireRetainedBrowserAdmissionV1(memory,invocation,source,model,control);
    if(!live||!stages.includes(request.stage)||request.component!==target.packageName)throw Error("Admitted serial browser stage required");
    return stageMemoryBytesV1(request.stage,request.inputBytes);
   },
   hold<T>(request:StageMemoryRequestV1,signal:AbortSignal,run:()=>Promise<T>):Promise<T>{
    requireRetainedBrowserAdmissionV1(memory,invocation,source,model,control);signal.throwIfAborted();const bytes=stageMemoryBytesV1(request.stage,request.inputBytes);
    if(!live||!stages.includes(request.stage)||request.component!==target.packageName||running!==0||bytes>budget||typeof run!=="function")throw Error("Admitted serial browser stage required");
    running++;peakRunning=Math.max(peakRunning,running);peakBytes=Math.max(peakBytes,bytes);
    const task=(async()=>{try{signal.throwIfAborted();const result=await run();signal.throwIfAborted();requireRetainedBrowserAdmissionV1(memory,invocation,source,model,control);return result;}finally{running--;}})();
    pending.add(task);void task.then(()=>pending.delete(task),error=>{pending.delete(task);if(!failed){failed=true;failure=error;}});return task;
   },
   stats:()=>Object.freeze({running,waiting:0,peakRunning,peakBytes})
  });
  scopes.set(memory,{invocation,source,model,control,component:held.model.intent.pluginId});
  try{const result=await body(memory,Object.freeze(Object.fromEntries(Object.entries({...isolated,...admitted}).filter((row):row is [string,string]=>row[1]!==undefined))));while(pending.size)await Promise.allSettled([...pending]);if(failed)throw failure;requireRetainedBrowserAdmissionV1(memory,invocation,source,model,control);return result;}finally{live=false;while(pending.size)await Promise.allSettled([...pending]);scopes.delete(memory);}
 },{environment:isolated,megabytes,signal:control.signal,retainReservation:true});
}

