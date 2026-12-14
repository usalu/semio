import {AsyncLocalStorage} from "node:async_hooks";
import {relative,resolve,isAbsolute,sep} from "node:path";
import {withLeaseTaskV1} from "../../../../../../../🔨️modules/🏃️process/🔒️leases/🧭️order/🟦️.ts";
import {schedulerCargoSelectionV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts";
import {schedulerSourceDigestV1,schedulerExecutableMatchesV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {withRepositoryExecutablePinV1} from "./🟦️.ts";

const portsV1={selection:schedulerCargoSelectionV1,digest:schedulerSourceDigestV1,proof:schedulerExecutableMatchesV1,pin:withRepositoryExecutablePinV1,task:withLeaseTaskV1};

/** 📌️ Retains a private executable pin and verifies the scheduler's exact source-cut proof. */
export async function withRepositorySchedulerPinV1<T>(input:Readonly<{workspace:string;sourceRoot:string;invocation:ScriptInvocation;control:ResourceLeaseControl;source:string}>,body:(scheduler:string,control:ResourceLeaseControl)=>Promise<T>,ports:typeof portsV1=portsV1):Promise<T>{
 const manifest=ports.selection().manifest,inside=(tail:string)=>!!tail&&!isAbsolute(tail)&&tail!==".."&&!tail.startsWith(".."+sep),snapshotTail=relative(input.sourceRoot,manifest),workspaceTail=relative(input.workspace,manifest),tail=inside(snapshotTail)?snapshotTail:workspaceTail;
 if(!inside(tail))throw Error("Contained scheduler manifest required");
 const digest=ports.digest(resolve(input.sourceRoot,tail)),fromCompiler=AsyncLocalStorage.snapshot();
 return ports.task(()=>ports.pin({workspace:input.workspace,invocation:input.invocation,phaseControl:input.control,source:input.source},(scheduler,control)=>fromCompiler(()=>{
  if(!ports.proof(scheduler,digest))throw Error("Pinned scheduler source proof changed");
  return body(scheduler,control);
 })));
}
