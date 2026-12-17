import {checkScriptInvocation,scriptInvocationBudget,type ScriptInvocation} from "../../../../../🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🟦️.ts";

/** 🌳 A child whose owner retains the exact root and descendant identities until cleanup has verified their disappearance. */
export interface OwnedAcceptanceChildV1 {
 readonly closed:Promise<void>;
 requestCancellation():void;
 cleanup():Promise<boolean>;
}
/** 🔌 Creates one held child; the adapter owns its complete tree and must not report verified cleanup without proving it. */
export interface OwnedAcceptancePortV1 { open():OwnedAcceptanceChildV1 }
/** 🧾 A bounded outcome; unverified cleanup is never represented as success. */
export type OwnedAcceptanceOutcomeV1=Readonly<{state:"completed"|"cancelled"|"timeout"|"failed"|"cleanup-unverified"}>;

/** 🛑 Requests cooperative cancellation first, then delegates bounded identity-verified tree cleanup to the owning adapter. */
export async function runOwnedAcceptanceV1(invocation:ScriptInvocation,port:OwnedAcceptancePortV1,budgetMilliseconds:number,graceMilliseconds:number,cleanupMilliseconds:number):Promise<OwnedAcceptanceOutcomeV1>{
 checkScriptInvocation(invocation);
 if(!Number.isSafeInteger(budgetMilliseconds)||budgetMilliseconds<1||!Number.isSafeInteger(graceMilliseconds)||graceMilliseconds<0||!Number.isSafeInteger(cleanupMilliseconds)||cleanupMilliseconds<1)throw Error("Finite acceptance lifecycle budgets required");
 const budget=scriptInvocationBudget(invocation,budgetMilliseconds),started=performance.now(),signal=invocation.control.signal,child=port.open();
 const closed=Promise.resolve(child.closed).then(()=>"completed" as const,()=>"failed" as const);
 let timer:ReturnType<typeof setTimeout>|undefined,abort:(()=>void)|undefined;
 const interrupted=new Promise<"cancelled"|"timeout">(resolve=>{
  abort=()=>resolve("cancelled");signal.addEventListener("abort",abort,{once:true});if(signal.aborted)abort();
  const arm=()=>{let parent:number|null;try{parent=invocation.control.remainingMilliseconds();}catch{resolve("timeout");return;}
   const left=Math.min(budget-(performance.now()-started),parent===null?Infinity:parent);
   if(!Number.isFinite(left)||left<=0){resolve("timeout");return;}timer=setTimeout(arm,Math.max(1,Math.min(left,1000)));};
  arm();
 });
 const state=await Promise.race([closed,interrupted]);
 if(timer!==undefined)clearTimeout(timer);if(abort)signal.removeEventListener("abort",abort);
 if(state==="cancelled"||state==="timeout"){
  try{child.requestCancellation();}catch{}
  let grace:ReturnType<typeof setTimeout>|undefined;
  await Promise.race([closed,new Promise<void>(resolve=>{grace=setTimeout(resolve,graceMilliseconds);})]);
  if(grace!==undefined)clearTimeout(grace);
 }
 let bound:ReturnType<typeof setTimeout>|undefined;
 const verified=await Promise.race([Promise.resolve().then(()=>child.cleanup()).then(value=>value===true,()=>false),new Promise<false>(resolve=>{bound=setTimeout(()=>resolve(false),cleanupMilliseconds);})]);
 if(bound!==undefined)clearTimeout(bound);
 return {state:verified?state:"cleanup-unverified"};
}
