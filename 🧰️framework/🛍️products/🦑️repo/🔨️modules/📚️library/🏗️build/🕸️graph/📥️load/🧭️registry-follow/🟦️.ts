import {clearPinnedAuthorityV1} from "../../../📥️inputs/🔏️revision/🟨️.mjs";
import {explainOwnerlessRoot,reconcileBuildOwnerRegistry} from "../../🧾️registry-consistency/🟦️.ts";
import {buildRepairCommandV1} from "../../../⚙️operations/🔤️options/🟦️.ts";
import {GRAPH_LIMITS_V1} from "../../🔐️authority/🟦️.ts";
import {followBoundV1} from "../🔁️inventory-rounds/🟦️.ts";
import {readBuildOwnerRegistryTextV1} from "../../🚪️admission/🟦️.ts";
import graphSchema from "../../🧬️schema/🔣️.json" with{type:"json"};
import {createReadTakenMemoV1,emitGraphPassNoticeV1} from "../♻️pass-reuse/🟦️.ts";
import type {TakenMemoV1} from "../../📥️inference/📦️project-nodes/♻️taken-memo/🟨️.mjs";
import {isOwnerFailureV1,registryFaultReasonV1} from "../🛟️owner-isolation/🟦️.ts";

/** 🪪️ The native roots a refused inference names because no registry row owns them yet (the two refusals of the native closure), whatever wrapper carried the message across the worker farm. */
export function pendingOwnerRootsV1(message:string):string[]{
  return [...new Set([...message.matchAll(/Native dependency has no build project owner: (.+?) \(required by|Canonical native dependency owner required: (\S+)/gu)].map(match=>(match[1]??match[2])!))];
}

/** 👻️ The owner roots whose Cargo or project manifest vanished while the graph was inferred (a refused project names the owner and the absent manifest), whatever wrapper carried the message across the worker farm. */
export function vanishedOwnerRootsV1(message:string):string[]{
  return [...new Set([...message.matchAll(/Build owner manifest absent: (.+?)\/(?:Cargo\.toml|[^\/\s]*project\.json) \(required by/gu)].map(match=>match[1]!))];
}

/** 🛠️ Reconciles only the named owner roots under the current physical registry. */
function adoptOwnerRegistryRootsV1(root:string,roots:readonly string[]):boolean{
  if(roots.length===0)return false;
  const result=reconcileBuildOwnerRegistry(root,{scope:roots,write:true});
  return result.added.length>0||result.removed.length>0;
}

/** 🧹️ Adds a row for every crate or project manifest of the tree that has none (additions only: no row is removed, moved or renamed), under the registry lock, so one fault repairs every ownerless crate a peer wrote by hand instead of one per read round. */
function adoptOwnerlessCratesV1(root:string):boolean{
  return reconcileBuildOwnerRegistry(root,{write:true,additionsOnly:true}).added.length>0;
}

/** 🤝️ Reconciles missing or vanished owners named in the inference fault and reports whether a row changed. */
export function adoptPendingBuildOwnersV1(root:string,message:string):boolean{
  return adoptOwnerRegistryRootsV1(root,[...pendingOwnerRootsV1(message),...vanishedOwnerRootsV1(message)]);
}

/** 🧱️ The typed refusal of a read whose dependency still names an owner root without a row at the final check, in English and German; its text is declared by the graph schema.
 * @see ../../🧬️schema/🔣️.json */
export function ownerRegistryRefusalV1(input:{roots:readonly string[];rounds:number;moved:boolean;cause:unknown}):Error{
  const text=graphSchema.definitions.OwnerRegistryRefusal.const,fill=(template:string)=>template.replace("{roots}",input.roots.join(", ")).replace("{rounds}",String(input.rounds)).replace("{moved}",String(input.moved)).replace("{command}",buildRepairCommandV1("build-owners-sync")).replace("{cause}",String((input.cause as Error)?.message??input.cause).slice(0,400));
  return Object.assign(new Error(fill(text.en)+" | "+fill(text.de),{cause:input.cause}),{code:text.code,roots:[...input.roots]});
}

/** 🧾️ The text that names the pending or vanished owner roots of a registry fault: the raw fault itself, or the reasons of a named failure whose owners all failed on a registry fault (a failure that also holds a real owner fault is never a registry fault). */
export function registryFaultTextV1(error:Error):string|undefined{
  if(isOwnerFailureV1(error)){
    const reasons=error.owners.map(owner=>registryFaultReasonV1(owner.code,owner.reason));
    return reasons.every(reason=>reason!==undefined)?reasons.join("\n"):undefined;
  }
  return registryFaultReasonV1("code"in error?error.code:undefined,error.message);
}

type RegistryCustodyOutcomeV1<T>={kind:"result";value:T}|{kind:"invalidated";fault:Error};

class ClosedOwnerRegistryInvalidationV1 extends Error{
  readonly fault:Error;
  constructor(fault:Error){super(fault.message,{cause:fault});this.fault=fault;}
}

/** 🚪️ Recognizes an expected registry fault after the physical operation returned and settled. */
export function isClosedOwnerRegistryInvalidationV1(error:unknown):boolean{
  return error instanceof ClosedOwnerRegistryInvalidationV1;
}

/** 🛟️ Carries only a named owner-registry fault through issued custody as data, then follows it after successful cleanup. */
export async function withOwnerRegistryCustodyV1<T>(signal:AbortSignal,hold:(contain:(run:()=>Promise<T>)=>Promise<RegistryCustodyOutcomeV1<T>>)=>Promise<RegistryCustodyOutcomeV1<T>>):Promise<T>{
  const outcome=await hold(async run=>{
    try{return {kind:"result",value:await run()};}
    catch(error){
      if(signal.aborted||!(error instanceof Error)||registryFaultTextV1(error)===undefined)throw error;
      return {kind:"invalidated",fault:error};
    }
  });
  signal.throwIfAborted();
  if(outcome.kind==="invalidated")throw new ClosedOwnerRegistryInvalidationV1(outcome.fault);
  return outcome.value;
}

/** 🎟️ The one round budget of a read: every owner pass the read follows and every registry restart spends from it, so the read ends at the bound however its attempts are cut (a spent budget seals the last completed pass with the later changes named, or refuses a read that completed none).
 * @see ../🔁️inventory-rounds/🟦️.ts */
export type RoundBudgetV1={used:number};

/** 🧠️ What the attempts of one registry follow share: the taken memo of the read, so a restart keeps every owner the earlier passes took (each is answered again only while its job and every row it consumed still hold), and the round budget of the read.
 * @see ../♻️pass-reuse/🟦️.ts */
export type RegistryCarryV1=Readonly<{takenMemo:TakenMemoV1;budget:RoundBudgetV1}>;

/** 🔎️ The reasons the repair of a refused read left each named root without a row, plus the error the repair itself met (it is never swallowed), so the refusal says what stands in the way. */
function registryRepairCauseV1(root:string,roots:readonly string[],fault:Error,failure:unknown):Error{
  const reasons=roots.map(path=>{try{return path+": "+explainOwnerlessRoot(root,path);}catch(error){return path+": "+(error as Error).message;}});
  const repair=failure===undefined?"":"; the repair failed: "+((failure as Error)?.message??String(failure));
  return Object.assign(new Error("["+reasons.join("; ")+repair+"] "+fault.message),{cause:fault});
}

/** 🧊️ A read bound to a held snapshot (`sourceRoot`) sees a frozen registry: it never follows or repairs (a repair would write the live registry and read it back as a move the cut cannot show), it refuses at once and names the live registry's view, so the next capture or the sync settles it. */
/** 🧭️ Retries a refused native-owner lookup when the registry changed or reconciliation repaired the named roots, carrying the taken memo of the read from one attempt to the next. The first refusal of a read also adds every other ownerless crate of the tree (one sweep, additions only), and every restart spends the one round budget of the read, so peers adding crates by hand end it at the bound. */
export async function settleOwnerRegistryV1<T>(root:string,attempt:(carried:RegistryCarryV1)=>Promise<T>,options:{aborted?:()=>boolean;say?:(line:string)=>void;sourceRoot?:string}={}):Promise<T>{
  const project=options.sourceRoot??root,{readBuildOwnerRegistrySourceV1}=await import("../../📥️inference/🟨️.mjs"),carried:RegistryCarryV1=Object.freeze({takenMemo:createReadTakenMemoV1(),budget:{used:0}});
  let swept=false;
  for(let round=0;;round++){
    const before=readBuildOwnerRegistrySourceV1(project);
    try{return await attempt(carried);}
    catch(error){
      if(!(error instanceof ClosedOwnerRegistryInvalidationV1))throw error;
      const fault=error.fault,message=registryFaultTextV1(fault)??fault.message,pending=pendingOwnerRootsV1(message),vanished=vanishedOwnerRootsV1(message);
      const roots=[...new Set([...pending,...vanished])];
      if(roots.length===0||options.aborted?.())throw fault;
      if(options.sourceRoot!==undefined)throw ownerRegistryRefusalV1({roots,rounds:round,moved:false,cause:registryRepairCauseV1(root,roots,fault,undefined)});
      const current=readBuildOwnerRegistrySourceV1(root,"current");
      let moved=current!==before,adopted=false,failure:unknown;
      let unresolved:readonly string[]=roots;
      try{
        const {owners}=readBuildOwnerRegistryTextV1(current);
        const owned=(path:string)=>owners.some(owner=>owner.root===path||owner.nativeRoots?.includes(path));
        unresolved=[...pending.filter(path=>!owned(path)),...vanished.filter(owned)];
        if(unresolved.length<roots.length)moved=true;
      }catch{moved=true;}
      try{adopted=adoptOwnerRegistryRootsV1(root,moved?unresolved:roots);}catch(problem){failure=problem;}
      if(!swept&&pending.length>0){swept=true;try{adopted=adoptOwnerlessCratesV1(root)||adopted;}catch(problem){failure??=problem;}}
      if(!moved&&!adopted)moved=readBuildOwnerRegistrySourceV1(root,"current")!==before;
      const bound=followBoundV1({round:carried.budget.used++,limit:GRAPH_LIMITS_V1.repairRounds,sealable:false});
      if(!moved&&!adopted||bound==="fail")throw ownerRegistryRefusalV1({roots,rounds:round,moved,cause:registryRepairCauseV1(root,roots,fault,failure)});
      clearPinnedAuthorityV1();
      emitGraphPassNoticeV1({round:round+1,moved:roots.length,evicted:0,heap:0});
      options.say?.("[graph-repair] "+JSON.stringify({round:round+1,registry:"followed",roots,adopted,moved,...(failure===undefined?{}:{failure:(failure as Error)?.message??String(failure)})})+"\n");
    }
  }
}
