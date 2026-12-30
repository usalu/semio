import {test,expect} from 'bun:test';
import Ajv2020 from 'ajv/dist/2020';
import protobuf from 'protobufjs/minimal';
import rows from './📦️channel-vectors.json';import schema from './📦️channel-vectors.schema.json';
import vectors from './🗃️vectors.json';
import {encodeReplayCommandBody,decodeReplayCommandBody,encodeReplayReplyBody,decodeReplayReplyBody} from './🟦️.ts';
import {encodeAppCommand,decodeAppCommand} from '../🎛️command-codec/🟦️.ts';
import {encodeAppFrame,decodeAppFrame} from '../🎞️frame-codec/🟦️.ts';
import {appChannelFrameBelongsTo,appChannelReplySequence,AppChannelRequestSequence} from '../🔢️request-sequence/🟦️.ts';
import {ReplyLedger} from '../📮️reply-ledger/🟦️.ts';
function action(row:any):any{const result:any={kind:row.name,...row.fields};delete result.seq;for(const key of ['inspection','totalBytes','operation','generation','completed','total'])if(key in result)result[key]=BigInt(result[key]);if(result.chunk!==undefined)result.chunk=Uint8Array.from(Buffer.from(result.chunk,'hex'));return result;}
function fixture(row:any){const inner=vectors.find((v:any)=>v.direction===row.direction&&v.name===row.body&&v.fields.seq===row.seq&&(row.body!=='poll'||v.fields.state==='ready'))!;return action(inner);}
test('registered channel tags carry one outer sequence and bounded action, matching protobuf',()=>{
 expect(new Ajv2020().validate(schema,rows)).toBe(true);
 for(const row of rows){const a=fixture(row),body=row.direction==='command'?encodeReplayCommandBody(a):encodeReplayReplyBody(a),expected=Uint8Array.from(Buffer.from(row.hex,'hex')),oracle=protobuf.Writer.create().uint32(row.direction==='command'?54:36).uint64(row.seq).bytes(body).finish();expect(oracle).toEqual(expected);
  if(row.direction==='command'){const value:any={ReplayCoverage:{seq:BigInt(row.seq),action:a}};expect(encodeAppCommand(value)).toEqual(expected);expect(decodeAppCommand(expected)).toEqual(value);}
  else{const value:any={ReplayCoverage:{in_reply_to:BigInt(row.seq),reply:a}};expect(encodeAppFrame(value)).toEqual(expected);expect(decodeAppFrame(expected)).toEqual(value);expect(appChannelReplySequence(value)).toBe(Number(row.seq));expect(appChannelFrameBelongsTo(value,Number(row.seq)+1,null)).toBe(false);}
 }
});
test('mailbox cannot route an out-of-safe-range sequence as an unscoped event',()=>{const frame:any={ReplayCoverage:{in_reply_to:9007199254740992n,reply:{kind:'begin',operation:0n,generation:0n}}};expect(appChannelReplySequence(frame)).toBeNull();expect(appChannelFrameBelongsTo(frame,1,null)).toBe(false);});
test('new envelopes reject oversized, truncated, noncanonical and trailing outer data',()=>{for(const hex of ['3680000100','3600800000','36000400016400','3600010000','2480000100','2400800000','24000300000100']){const bytes=Uint8Array.from(Buffer.from(hex,'hex'));expect(()=>bytes[0]===54?decodeAppCommand(bytes):decodeAppFrame(bytes)).toThrow();}for(const tag of [54,36]){const bytes=Uint8Array.from([tag,0,193,128,4]);expect(()=>tag===54?decodeAppCommand(bytes):decodeAppFrame(bytes)).toThrow();}});

test('real Worker round trips the same command and reply bytes without fabricating a response',async()=>{
 const worker=new Worker(new URL('./📦️channel-worker.ts',import.meta.url).href,{type:'module'});
 try{for(const row of rows){const bytes=Uint8Array.from(Buffer.from(row.hex,'hex'));const response=await new Promise<any>((resolve,reject)=>{worker.onmessage=e=>resolve(e.data);worker.onerror=e=>reject(Error(e.message));worker.postMessage({direction:row.direction,wire:bytes});});expect(response.error).toBeUndefined();expect(response.wire).toEqual(bytes);}}finally{worker.terminate();}
});

test('actual reply ledger correlates replay frames by exact checked sequence',async()=>{
 const sent:Uint8Array[]=[];const handle:any={enqueue:(_id:number,wires:Uint8Array[])=>sent.push(wires[0])};
 const ledger=new ReplyLedger(handle,new AppChannelRequestSequence(),7,{closed:false} as any);
 const action:any={kind:'begin',document:'d',inspection:0n,frameCount:1,totalBytes:1n};
 const first=ledger.send({ReplayCoverage:{seq:1n,action}}),second=ledger.send({ReplayCoverage:{seq:2n,action}});
 expect(decodeAppCommand(sent[0])).toEqual({ReplayCoverage:{seq:1n,action}});expect(ledger.size).toBe(2);
 const reply:any={ReplayCoverage:{in_reply_to:2n,reply:{kind:'begin',operation:2n,generation:0n}}};
 ledger.settle([decodeAppFrame(encodeAppFrame(reply))],()=>{});expect(await second).toEqual([reply]);expect(ledger.size).toBe(1);
 const firstReply:any={ReplayCoverage:{in_reply_to:1n,reply:{kind:'begin',operation:1n,generation:0n}}};ledger.settle([decodeAppFrame(encodeAppFrame(firstReply))],()=>{});expect(await first).toEqual([firstReply]);expect(ledger.size).toBe(0);
});
