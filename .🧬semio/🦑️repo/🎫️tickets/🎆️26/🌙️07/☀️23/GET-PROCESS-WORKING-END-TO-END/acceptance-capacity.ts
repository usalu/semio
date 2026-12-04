import {spawn} from "node:child_process";
import {settleOwnedChildV1, requireOwnedChildTerminalV1, type OwnedSettleableChildV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/🏁️settlement/🟦️.ts";

/** 🏁️ Requires a positively observed successful terminal before publishing a measurement. */
export async function settleAcceptanceChildV1(child:OwnedSettleableChildV1,label:string,signal:AbortSignal,options:Parameters<typeof settleOwnedChildV1>[2]={}):Promise<void>{
 const terminal=await settleOwnedChildV1(child,label,options);
 signal.throwIfAborted();
 const result=requireOwnedChildTerminalV1(terminal,label,child.pid);
 if(result.code!==0||result.signal!==null)throw Error(`Acceptance child failed: ${label} (${result.signal??result.code})`);
}

/** 🚀️ Runs the owned measurement with inherited output and bounded missing-terminal detection. */
export async function runAcceptanceChildV1(command:readonly string[],cwd:string,env:NodeJS.ProcessEnv,signal:AbortSignal,observe?:(stage:string,pid:number|undefined)=>void):Promise<void>{
 signal.throwIfAborted();
 const child=spawn(command[0]!,command.slice(1),{cwd,env,stdio:["ignore","inherit","inherit"]});
 observe?.("child-spawned",child.pid);
 let spawnError:Error|undefined;child.once("error",error=>{spawnError=error});
 const abort=()=>child.kill();signal.addEventListener("abort",abort,{once:true});if(signal.aborted)abort();
 try{await settleAcceptanceChildV1(child,command[0]!,signal);observe?.("child-settled",child.pid);}catch(error){throw spawnError??error;}finally{signal.removeEventListener("abort",abort);}
}

/** 🔐️ Publishes only while the exact owned ticket retains its successful, uncancelled completion. */
export async function publishAcceptedMeasurementV1(store:import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/💾️store/🟦️.ts").SchedulerStoreV1,result:{exit:string;shared:boolean;jobId:string},request:{id:string;key:string},signal:AbortSignal,publish:()=>void):Promise<void>{
 const ticket=result.jobId,lineage=ticket===request.id||Array.from({length:store.policy.maxResubmits},(_,index)=>`${request.id}~${index+1}`).includes(ticket);
 if(result.exit!=="ok"||result.shared||!lineage)throw Error("Native source capture did not own its scheduled ticket");
 const {schedulerTicketStateV1}=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🟦️.ts");
 await store.transact((state,at)=>{
  signal.throwIfAborted();
  const row=schedulerTicketStateV1(store.policy,state,ticket,at),finished=state.finished.findLast(entry=>entry.tickets.includes(ticket));
  if(row.status!=="finished"||row.exit!=="ok"||finished?.jobId!==result.jobId||finished.key!==request.key)throw Error("Native source ticket did not finish successfully without cancellation");
  publish();return{events:[],result:undefined};
 },undefined,"acceptance-publish");
}

/** 📸️ Publishes a sealed source only after its owner gives back the idle reservation. */
export async function sealAndHoldV1<T>(ports:{seal:()=>Promise<T>;settle:()=>void;shrink?:()=>Promise<void>;publish:(receipt:T)=>void;hold:(receipt:T)=>Promise<void>;release:()=>void}):Promise<void>{
 try{const receipt=await ports.seal();ports.settle();await ports.shrink?.();ports.publish(receipt);await ports.hold(receipt);}finally{ports.release();}
}

/** 🗓️ Releases the scheduled capture ticket after sealing while retaining its source holder. */
export async function scheduledHeldSourceV1(schedule:(work:(context:{signal:AbortSignal})=>Promise<{exit:"ok"}>,signal:AbortSignal)=>Promise<{exit:string;shared:boolean}>,hold:(ready:()=>void,signal:AbortSignal)=>Promise<void>,signal:AbortSignal):Promise<void>{
 const controller=new AbortController();let holding:Promise<void>|undefined;
 const cancel=()=>controller.abort(signal.reason);signal.addEventListener("abort",cancel,{once:true});if(signal.aborted)cancel();
 try{
  const result=await schedule(async context=>{
   const abort=()=>controller.abort(context.signal.reason);context.signal.addEventListener("abort",abort,{once:true});if(context.signal.aborted)abort();
   try{
    let ready!:()=>void;const sealed=new Promise<void>(resolve=>{ready=resolve});
    holding=Promise.resolve().then(()=>hold(ready,controller.signal));
    await Promise.race([sealed,holding.then(()=>{throw Error("Source holder exited before seal")})]);
    controller.signal.throwIfAborted();return {exit:"ok"};
   }finally{context.signal.removeEventListener("abort",abort);}
  },controller.signal);
  if(result.exit!=="ok"||result.shared||!holding)throw Error("Source capture did not own its scheduled ticket");
  await holding;
 }catch(error){controller.abort(error);await holding?.catch(()=>undefined);throw error;}
 finally{signal.removeEventListener("abort",cancel);}
}

/** 🌡️ Reduces the parked holder's own grant only after its recent RSS samples settle. */
export function createHeldSourceRaterV1(ports:{signal:AbortSignal;shrink:(target:number)=>Promise<number>}){
 let reserved=1024;const samples:number[]=[];
 const rate=async(rss:number):Promise<number>=>{
  ports.signal.throwIfAborted();
  if(!Number.isFinite(rss)||rss<0)throw Error("Valid acceptance source RSS required");
  const target=Math.min(1024,Math.max(512,Math.ceil(rss/1048576*1.5+128)));
  if(target<reserved){
   const released=await ports.shrink(target);ports.signal.throwIfAborted();
   if(released<reserved-target)throw Error("Acceptance source reservation did not shrink");
   reserved=target;
  }
  return reserved;
 };
 return {
  initial:rate,
  async sample(rss:number):Promise<number|undefined>{
   ports.signal.throwIfAborted();
   if(!Number.isFinite(rss)||rss<0)throw Error("Valid acceptance source RSS required");
   samples.push(rss);if(samples.length>3)samples.shift();
   return samples.length===3?rate(Math.max(...samples)):undefined;
  },
 };
}
