import {spyOn} from "bun:test";
import * as routing from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

/** 🪪️ What a repository command law declares about the Original it runs under: the owner and the finite or unbounded (`0`) elapsed budget the process was born with, its capabilities, an optional own cancellation signal, and an awaited hook that sees every publication before it is advanced (it may delay or refuse it). @see ../../🟦️.ts */
export type RepositoryOriginalOptionsV1=Readonly<{owner:string;maximumElapsedMilliseconds:number;capabilities?:object;signal?:AbortSignal;beforePublication?:(stage:string)=>Promise<void>}>;

/** 🌱️ Issues one genuine Original process birth through the product's own envelope constructor and runs `body` beneath it (beneath a derived signal scope when a signal is declared), handing it the stages the repository command advanced so far; a structural copy of an invocation is refused by the product, so no law holds one. */
export async function withRepositoryOriginalV1<T>(options:RepositoryOriginalOptionsV1,body:(invocation:ScriptInvocation,stages:readonly string[])=>Promise<T>):Promise<T>{
 const stages:string[]=[],advance=routing.advanceScriptInvocation,spy=spyOn(routing,"advanceScriptInvocation").mockImplementation(async(invocation,command,stage)=>{stages.push(stage);await options.beforePublication?.(stage);await advance(invocation,command,stage);});
 try{
  return await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:options.owner,maximumElapsedMilliseconds:options.maximumElapsedMilliseconds},options.capabilities??{},Date.now()),async original=>{
   if(options.signal===undefined)return body(original,stages);
   return routing.withScriptInvocationSignalV1(original,options.signal,async invocation=>{try{return await body(invocation,stages);}finally{if(options.signal!.aborted)routing.acknowledgeScriptInvocationSignalStopV1(invocation);}});
  });
 }finally{spy.mockRestore();}
}
