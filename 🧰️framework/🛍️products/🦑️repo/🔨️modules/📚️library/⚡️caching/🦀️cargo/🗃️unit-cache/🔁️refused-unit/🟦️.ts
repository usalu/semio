/** 🔁️ The exit status of the build scheduler for a unit the broker refused beyond its parent memory grant (`EX_TEMPFAIL`).
 * @see ../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🦀️.rs */
export const PARENT_MEMORY_EXIT_V1=75;

/** 🔁️ Settles a unit the broker refused beyond its grant (a transient refusal, never a build failure): the unit frees its local slot, is offered to the fleet and, while no machine takes it, is queued again after a pause until the grant has grown (the broker asks for growth on every attempt); other units keep running meanwhile. Only a cancellation ends the wait, with the status of the signal.
 * @see ../🧪️tests/🔁️refused-unit/🟦️.ts */
export async function settleRefusedUnitV1<T extends Readonly<{status:number}>>(input:Readonly<{first:T;attempt:()=>Promise<T>;offload:()=>Promise<T|undefined>;release:()=>void;wait:(milliseconds:number)=>Promise<void>;pauseMilliseconds:number;cancelled:()=>number|undefined;report:(text:string)=>void}>):Promise<T>{
 let outcome=input.first,rounds=0;
 while(outcome.status===PARENT_MEMORY_EXIT_V1){
  const stop=input.cancelled();if(stop!==undefined)return{...outcome,status:stop};
  input.release();
  input.report(`unit refused beyond its memory grant, offered to the fleet or queued again (round ${++rounds}) / Einheit über ihrer Speicherzuteilung abgelehnt, der Flotte angeboten oder erneut eingereiht (Runde ${rounds})`);
  const remote=await input.offload();if(remote!==undefined)return remote;
  await input.wait(input.pauseMilliseconds);
  outcome=await input.attempt();
 }
 return outcome;
}
