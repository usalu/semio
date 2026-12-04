/** 🔬️ Drives the load reporter 2 000 turns on one long-lived signal with a fake scheduler and counts the abort listeners left on that signal: the per-turn composite is gone, so none may stay.
 * @see ../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🌡️load/🟦️.ts */
import {runRemoteExecutionReporterV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🌡️load/🟦️.ts";
const controller=new AbortController(),signal=controller.signal,live=new Set<unknown>(),add=signal.addEventListener.bind(signal),remove=signal.removeEventListener.bind(signal);
signal.addEventListener=((type:string,listener:any,options?:any)=>{if(type==="abort")live.add(listener);add(type,listener,options);}) as typeof signal.addEventListener;
signal.removeEventListener=((type:string,listener:any,options?:any)=>{if(type==="abort")live.delete(listener);remove(type,listener,options);}) as typeof signal.removeEventListener;
let turns=0,peak=0,sawSignal=true;
const fake=(async(_url:string,init:RequestInit)=>{turns++;peak=Math.max(peak,live.size);sawSignal&&=init.signal instanceof AbortSignal&&!init.signal.aborted;if(turns>=2000)queueMicrotask(()=>controller.abort());return new Response(null,{status:204});}) as unknown as typeof fetch;
await runRemoteExecutionReporterV1({scheduler:"http://scheduler.test",fetch:fake,intervalSeconds:0,signal,report:async()=>({}) as never});
console.log(JSON.stringify({turns,peakListenersDuringTurns:peak,listenersLeft:live.size,boundedSignalEachTurn:sawSignal}));
