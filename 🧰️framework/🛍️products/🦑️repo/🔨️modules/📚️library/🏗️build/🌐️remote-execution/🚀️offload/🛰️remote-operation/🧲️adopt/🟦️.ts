import {resolve} from "node:path";
import type {GenerationHeadCandidateV1} from "../../../../🕸️graph/🕰️generations/🌐️remote-exchange/🟦️.ts";
import {remoteFaultV1,type RemoteAdoptionV1,type RemoteFaultV1} from "../📐️policy/🟦️.ts";

/** 🧬️ The head the fleet store must hold for an adoption: the producer's manifest digest with its origin, generation, scope, registry identity, platform and implementation. */
export const remoteHeadOfAdoptionV1=(adoption:RemoteAdoptionV1):GenerationHeadCandidateV1=>({manifest:adoption.manifest,origin:adoption.origin,generation:adoption.generation,scope:adoption.scope,identity:adoption.identity,platform:adoption.platform,implementation:adoption.implementation});

/** 🧾️ The adoption record of a head a worker published. */
export const remoteAdoptionOfHeadV1=(head:GenerationHeadCandidateV1):RemoteAdoptionV1=>({manifest:head.manifest,origin:head.origin,generation:head.generation,scope:head.scope,identity:head.identity,platform:head.platform,implementation:head.implementation});

/** 🔌️ The seam to the pinned restore of the graph: `adopt` takes exactly the expected head (the outcome names why it did not). */
export type RemoteAdoptPortV1=(head:GenerationHeadCandidateV1,signal:AbortSignal)=>Promise<Readonly<{status:string;generation?:number;reason?:string}>>;

/** 🎯️ Adopts the sealed generation a worker reports, by its manifest digest: restored (or already held, `current`/`local`) is success; anything else is the typed fault `adoption` naming the outcome in English and German. Never copies a generation through the answer of the operation. */
export async function adoptRemoteGenerationV1(input:Readonly<{adoption:RemoteAdoptionV1;port:RemoteAdoptPortV1;signal:AbortSignal}>):Promise<Readonly<{ok:true;generation:number;digest:string}>|Readonly<{ok:false;fault:RemoteFaultV1}>>{
 let outcome:Awaited<ReturnType<RemoteAdoptPortV1>>;
 try{outcome=await input.port(remoteHeadOfAdoptionV1(input.adoption),input.signal);}catch(error){return{ok:false,fault:remoteFaultV1("adoption",{detail:String((error as Error)?.message??error).slice(0,200)})};}
 if(outcome.status==="restored"||outcome.status==="current"||outcome.status==="local")return{ok:true,generation:outcome.generation??input.adoption.generation,digest:input.adoption.manifest};
 return{ok:false,fault:remoteFaultV1("adoption",{detail:`${outcome.status}${outcome.reason===undefined?"":": "+outcome.reason}`})};
}

/** 🏭️ The production adopt port: the pinned restore of the head adoption lane on this machine (`adoptHeadByDigestV1`), under the fleet identity of the checkout. `undefined` where this machine is no fleet member. */
export async function createRemoteAdoptPortV1(root:string,environment:NodeJS.ProcessEnv):Promise<RemoteAdoptPortV1|undefined>{
 const {readFleetMachineV1}=await import("../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"),machine=readFleetMachineV1(root);
 if(machine===undefined||machine.storeRoot===undefined)return undefined;
 const {adoptHeadByDigestV1}=await import("../../../🛰️sidecar/🕸️graph/📥️adoption/🟦️.ts"),{machinePathV1}=await import("../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts");
 return (expected,signal)=>adoptHeadByDigestV1({root:resolve(root),origin:machine.originId,store:machine.storeRoot!,steerDirectory:machinePathV1(root,".cache","f","graph-server"),environment,signal,expected});
}

/** 🔭️ The publisher of a worker: after a sealed read it names the complete head of its own origin in the fleet store as the adoption record; `undefined` when it holds none. */
export function publishedAdoptionOfV1(root:string,environment:NodeJS.ProcessEnv,origin:string):()=>Promise<RemoteAdoptionV1|undefined>{
 return async()=>{
  const {readFleetMachineV1}=await import("../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"),machine=readFleetMachineV1(root);
  if(machine===undefined||machine.storeRoot===undefined)return undefined;
  const {publishedHeadV1}=await import("../../../🛰️sidecar/🕸️graph/📥️adoption/🟦️.ts"),{machinePathV1}=await import("../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts"),head=await publishedHeadV1({root:resolve(root),origin,store:machine.storeRoot,steerDirectory:machinePathV1(root,".cache","f","graph-server"),environment,signal:AbortSignal.timeout(600000)});
  return head===undefined?undefined:remoteAdoptionOfHeadV1(head);
 };
}
