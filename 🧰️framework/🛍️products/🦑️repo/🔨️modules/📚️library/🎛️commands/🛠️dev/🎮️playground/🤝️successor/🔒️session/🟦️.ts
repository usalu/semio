import {closeOwnedCommandChannelV1,readOwnedCommandChannelTerminalV1,type OwnedCommandChannelV1} from "../../../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";

/** 🪢️ Runs a cancellable callback while the exact owned renderer channel remains alive and joins that child on every exit. */
export async function withRetainedRendererChannelV1<T>(channel:OwnedCommandChannelV1,control:ResourceLeaseControl,body:(signal:AbortSignal)=>Promise<T>):Promise<T>{
 checkResourceLeaseControl(control);if(typeof body!=="function")throw Error("Renderer callback required");
 const stop=new AbortController(),abort=()=>stop.abort(control.signal.reason??Error("Renderer session cancelled"));
 control.signal.addEventListener("abort",abort,{once:true});if(control.signal.aborted)abort();
 const cancelled=new Promise<never>((_,reject)=>{if(stop.signal.aborted)reject(stop.signal.reason);else stop.signal.addEventListener("abort",()=>reject(stop.signal.reason),{once:true});});
 const ended=readOwnedCommandChannelTerminalV1(channel).then(()=>{throw Error("Retained renderer ended during callback");});
 try{const value=await Promise.race([Promise.resolve().then(()=>body(stop.signal)),ended,cancelled]);checkResourceLeaseControl(control);return value;}
 finally{stop.abort(Error("Renderer session closed"));control.signal.removeEventListener("abort",abort);await closeOwnedCommandChannelV1(channel);}
}
