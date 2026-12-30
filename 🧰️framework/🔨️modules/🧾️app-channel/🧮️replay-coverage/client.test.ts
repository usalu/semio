import {encodeBackboneMessage} from "../../🛰️backbone/🔀️message/🟦️.ts";
import {test,expect} from 'bun:test';
import {AppChannelClient} from '../🟦️.ts';
import {AppChannelRequestSequence} from '../🔢️request-sequence/🟦️.ts';
import {decodeAppCommand} from '../🎛️command-codec/🟦️.ts';
import {encodeAppFrame} from '../🎞️frame-codec/🟦️.ts';

const frame=(...bytes:number[])=>encodeBackboneMessage({kind:"mutations",envelopes:Uint8Array.from(bytes)});

function harness(options:{holdAck?:boolean;stale?:boolean;abort?:AbortController}={}){
 const commands:any[]=[],queue:any[]=[],pending:Array<(value:any)=>void>=[];let closed=false,first=0,bytes:number[]=[],current=0;const ack=Promise.withResolvers<void>();
 const emit=(value:any)=>{const waiter=pending.shift();if(waiter)waiter({done:false,value});else queue.push(value);};
 const outcomes={ [Symbol.asyncIterator](){return {next(){if(queue.length)return Promise.resolve({done:false,value:queue.shift()});if(closed)return Promise.resolve({done:true});return new Promise(resolve=>pending.push(resolve));},return(){closed=true;for(const waiter of pending.splice(0))waiter({done:true});return Promise.resolve({done:true});}};}};
 const handle:any={outcomes,enqueue(instance:number,wires:Uint8Array[]){const cmd:any=decodeAppCommand(wires[0]);const {seq,action}=cmd.ReplayCoverage;commands.push(action);const scope={operation:action.kind==='begin'?seq:action.operation,generation:action.kind==='begin'?77n:action.generation};let reply:any={kind:action.kind,...scope};
  if(action.kind==='begin'){current++;bytes=[];first=0;}else if(action.kind==='append'){reply.acceptedBytes=first++===0?0:action.chunk.length;if(reply.acceptedBytes)bytes.push(...action.chunk);if(options.stale)reply.generation=78n;}
  else if(action.kind==='poll'){reply={...reply,state:options.abort&&!options.abort.signal.aborted?'pending':'ready',completed:0n,total:0n};if(options.abort&&!options.abort.signal.aborted)setTimeout(()=>options.abort!.abort(),0);}
  else if(action.kind==='read')reply={...reply,offset:action.offset,indices:bytes.at(-2)===1?[0]:[],done:true};
  const send=()=>emit({instanceId:instance,frames:[encodeAppFrame({ReplayCoverage:{in_reply_to:seq,reply}})]});
  if(action.kind==='acknowledge'&&options.holdAck)void ack.promise.then(send);else queueMicrotask(send);
 }};
 const client=new AppChannelClient(handle,new AppChannelRequestSequence(),9,'fixture');return {client,commands,ack};
}

test('client proves separate frames sequentially without detaching originals or exposing pre-ack results',async()=>{
 const h=harness({holdAck:true}),frames=[frame(1,2),frame(2,3)],progress:Array<[number,number|null]>=[];let done=false;
 const pending=h.client.readDocumentReplayCoverage('doc',0,frames,undefined,(n,total)=>progress.push([n,total])).then(value=>{done=true;return value;});
 while(!h.commands.some(a=>a.kind==='acknowledge'))await new Promise(r=>setTimeout(r,0));expect(done).toBe(false);expect([...frames[0]!.slice(-2)]).toEqual([1,2]);h.ack.resolve();
 expect(await pending).toEqual([0]);expect(frames.map(f=>[...f.slice(-2)])).toEqual([[1,2],[2,3]]);expect(h.commands.filter(a=>a.kind==='begin').map(a=>a.frameCount)).toEqual([1,1]);
 expect(progress.every((row,i)=>i===0||row[0]>=progress[i-1]![0])).toBe(true);expect(progress.at(-1)).toEqual([frames[0]!.length+frames[1]!.length+2,frames[0]!.length+frames[1]!.length+2]);h.client.dispose();
});

test('stale scoped response and cancellation retire safely without proof',async()=>{
 const h=harness({stale:true});await expect(h.client.readDocumentReplayCoverage('doc',0,[frame(1,2)])).rejects.toThrow();expect(h.commands.map(a=>a.kind).slice(-3)).toEqual(['cancel','poll','acknowledge']);h.client.dispose();
 const abort=new AbortController(),a=harness({abort});await expect(a.client.readDocumentReplayCoverage('doc',0,[frame(1,2)],abort.signal)).rejects.toMatchObject({name:'AbortError'});expect(a.commands.map(v=>v.kind).slice(-3)).toEqual(['cancel','poll','acknowledge']);a.client.dispose();
});

test('unsupported atomic frames and invalid witness are refused before admission',async()=>{const h=harness();await expect(h.client.readDocumentReplayCoverage('doc',0,[Uint8Array.of(128,0,71,1,1)])).rejects.toThrow();await expect(h.client.readDocumentReplayCoverage('doc',-1,[frame(1,2)])).rejects.toThrow();expect(h.commands).toEqual([]);h.client.dispose();});

test('cancellation while copying a large source preserves the original and sends no native work',async()=>{
 const h=harness(),abort=new AbortController(),payload=new Uint8Array(2*1024*1024);payload[0]=7;payload[payload.length-1]=9;const large=encodeBackboneMessage({kind:"mutations",envelopes:payload});
 setTimeout(()=>abort.abort(),0);await expect(h.client.readDocumentReplayCoverage('doc',0,[large],abort.signal)).rejects.toMatchObject({name:'AbortError'});
 expect(large.length).toBeGreaterThan(2*1024*1024);expect(large.at(-1)).toBe(9);expect(h.commands).toEqual([]);h.client.dispose();
});

test('an unsupported later frame refuses the entire request before the first admission',async()=>{
 const h=harness();await expect(h.client.readDocumentReplayCoverage('doc',0,[frame(1,2),Uint8Array.of(128,0,71,1,1)])).rejects.toThrow();expect(h.commands).toEqual([]);h.client.dispose();
});

test("wrapped atomic parts stay pending while ordinary frames settle independently",async()=>{
 const part=new Uint8Array(43);part.set([128,0,71,1]);new DataView(part.buffer).setUint32(36,1,true);part[42]=7;
 const atomic=encodeBackboneMessage({kind:"mutations",envelopes:part});
 const ordinary=encodeBackboneMessage({kind:"mutations",envelopes:Uint8Array.of(1,2)});
 const h=harness(),progress:Array<[number,number|null]>=[];
 expect(await h.client.readDocumentReplayCoverage("doc",0,[ordinary,atomic,ordinary],undefined,(a,b)=>progress.push([a,b]))).toEqual([0,2]);
 expect(h.commands.filter(a=>a.kind==="begin")).toHaveLength(2);
 expect(h.commands.filter(a=>a.kind==="append").every(a=>a.frameBytes===ordinary.length)).toBe(true);
 expect(progress.every((row,i)=>i===0||row[0]>=progress[i-1]![0])).toBe(true);h.client.dispose();
});

test("atomic-only input does not start a job and malformed wrapped atomic parts fail before admission",async()=>{
 const part=new Uint8Array(43);part.set([128,0,71,1]);new DataView(part.buffer).setUint32(36,1,true);part[42]=7;
 const h=harness(),atomic=encodeBackboneMessage({kind:"mutations",envelopes:part});
 expect(await h.client.readDocumentReplayCoverage("doc",0,[atomic])).toEqual([]);expect(h.commands).toEqual([]);
 part[36]=0;const malformed=encodeBackboneMessage({kind:"mutations",envelopes:part});
 await expect(h.client.readDocumentReplayCoverage("doc",0,[frame(1,2),malformed])).rejects.toThrow();expect(h.commands).toEqual([]);h.client.dispose();
});
