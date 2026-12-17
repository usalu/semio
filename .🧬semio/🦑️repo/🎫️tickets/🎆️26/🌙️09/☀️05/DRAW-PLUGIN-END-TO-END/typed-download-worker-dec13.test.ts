import { expect, test } from "bun:test";
import { shardWorkerMessageHandlerSource } from "./worker.ts";
test("forwards exact token and budget only to captured activation", async () => {
 let callback: (event: unknown)=>Promise<void> = async()=>{}, replyValue: unknown, failure: unknown, calls=0;
 const origin={receiver:3,operation:9007199254740993n,generation:9007199254740995n,sequence:9,attempt:2}, budget={work:3}, receipt={outcome:"accepted",refusal:null};
 const actor={activationGeneration:7n,api:{readTypedDownload:async (t:unknown,b:unknown)=>{ calls++; expect(t).toEqual(origin); expect(b).toEqual(budget); return receipt; },retireTypedDownload:async (t:unknown,b:unknown)=>{ calls++; expect(t).toEqual(origin); expect(b).toEqual(budget); return receipt; }}};
 const self={addEventListener:(_name:string,fn:typeof callback)=>{callback=fn;},postMessage:()=>{}};
 const bindings={self,actors:new Map([["a",actor]]),hopEpochNow:()=>0,noteHostInput:()=>0,beat:()=>0,beginRequest:()=>{},endRequest:()=>{},enterActorTurn:async()=>()=>{},reply:(_id:unknown,value:unknown)=>{replyValue=value;},replyError:(_id:unknown,error:unknown)=>{failure=error;},reportWorkerFault:()=>{},faultPhase:"idle",faultActorId:"",lastReplyCloneMs:0};
 new Function(...Object.keys(bindings),shardWorkerMessageHandlerSource())(...Object.values(bindings));
 for (const kind of ["readTypedDownload","retireTypedDownload"]) { await callback({data:{kind,requestId:"r",actorId:"a",activationGeneration:7n,origin,budget}}); expect(replyValue).toBe(receipt); }
 expect(calls).toBe(2); await callback({data:{kind:"retireTypedDownload",requestId:"r",actorId:"a",activationGeneration:8n,origin,budget}}); expect(String(failure)).toContain("activation-mismatch"); expect(calls).toBe(2); failure=undefined; await callback({data:{kind:"readTypedDownload",requestId:"r",actorId:"a",activationGeneration:7n,origin:{...origin,attempt:256},budget}}); expect(String(failure)).toContain("typed-download-origin-invalid"); expect(calls).toBe(2);
});
