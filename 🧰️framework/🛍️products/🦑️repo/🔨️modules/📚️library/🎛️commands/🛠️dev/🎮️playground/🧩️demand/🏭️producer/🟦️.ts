import {withRequestedIssuedResourceControlV1,type ScriptInvocation} from "@semio-tech/process/routing";
import type {ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../../📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import {requireOwnedPlaygroundSourceCutV1,type PlaygroundSourceCutV1} from "../../../📸️cut/🟦️.ts";
import {requirePreparedComponentCutV1,requirePreparedComponentCutPlanV1,type PreparedComponentCutV1} from "../../../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts";
import type {DescriptorEmitterPinV1} from "../../../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/📋️contract/🟦️.ts";
import {withComponentDemandTransportV1,type ComponentDemandChannelV1} from "../🟦️.ts";
import { refuseDevV1 } from "../../../📖️texts/🟦️.ts";

type Producer=(id:string,invocation:ScriptInvocation,control:ResourceLeaseControl,proof:PreparedComponentCutV1)=>Promise<void>;
const channels=new WeakMap<ComponentDemandChannelV1,Readonly<{invocation:ScriptInvocation;cut:PlaygroundSourceCutV1;control:ResourceLeaseControl;proof:PreparedComponentCutV1}>>();

/** 🪪️ Checks the exact live channel retained by the prepared cut owner. */
export function requirePreparedComponentDemandChannelV1(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,proof:PreparedComponentCutV1,channel:ComponentDemandChannelV1):void{
 const owner=channels.get(channel);if(!owner||owner.invocation!==invocation||owner.cut!==cut||owner.proof!==proof||requireOwnedPlaygroundSourceCutV1(invocation,cut)!==requirePreparedComponentCutV1(proof,invocation,owner.control))throw refuseDevV1("invalid","playground.live-prepared-component-demand-channel-required");
}


/** 🧩️ Retains the parent cut and admits only the selected prepared component plan. */
export function withPreparedComponentDemandServiceV1<T>(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,control:ResourceLeaseControl,proof:PreparedComponentCutV1,ids:readonly string[],produce:Producer,body:(channel:ComponentDemandChannelV1)=>Promise<T>):Promise<T>{
 const check=(phase:ResourceLeaseControl,selection:ReadonlySet<string>)=>{if(requireOwnedPlaygroundSourceCutV1(invocation,cut)!==requirePreparedComponentCutV1(proof,invocation,phase))throw refuseDevV1("invalid","playground.exact-prepared-source-cut-required");requirePreparedComponentCutPlanV1(proof,invocation,phase,selection);};
 const selected=new Set(ids);if(selected.size!==ids.length||typeof produce!=="function")throw refuseDevV1("invalid","playground.unique-prepared-component-selection-required");check(control,selected);
 return withComponentDemandTransportV1([...selected],(id,signal)=>withRequestedIssuedResourceControlV1(control,0,async phase=>{check(phase,new Set([id]));await produce(id,invocation,phase,proof);check(phase,new Set([id]));},signal),async channel=>{channels.set(channel,{invocation,cut,control,proof});try{return await body(channel);}finally{channels.delete(channel);}});
}

/** 🏭️ Runs each selected component through the authored driver under the same prepared Original. */
export function withPreparedComponentDemandV1<T>(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,control:ResourceLeaseControl,proof:PreparedComponentCutV1,ids:readonly string[],body:(channel:ComponentDemandChannelV1)=>Promise<T>,emitterPin?:DescriptorEmitterPinV1):Promise<T>{
 const workspace=readNativeCallerAuthorityV1(invocation.capabilities).repositoryRoot;
 return withPreparedComponentDemandServiceV1(invocation,cut,control,proof,ids,async(id,original,phase,preparedCut)=>{
  const [{buildComponentClosureV1},{repositoryCargoNetworkV1}]=await Promise.all([import(new URL("../../../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts",import.meta.url).href),import("@semio-tech/repo-lib/cargo")]);
  await buildComponentClosureV1(workspace,new Set([id]),{facet:"browser",invocation:original,control:phase,network:repositoryCargoNetworkV1(original,workspace),preparedCut,...emitterPin===undefined?{}:{emitterPin}});
 },body);
}
