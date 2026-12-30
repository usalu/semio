import {documentBackboneHasOrdinaryMutationsV1} from "../../🛰️backbone/🔀️message/🟦️.ts";
/** 🧮️ Drives strictly inspected replay proofs through the normal instance mailbox. */
import type {ReplayCommand,ReplayCommandBody,ReplayReply,ReplayReplyBody} from '../../🪢️wire-contracts/🟦️.ts';
import type {ReplyLedger} from '../📮️reply-ledger/🟦️.ts';
import {archiveStallWatchV1,ARCHIVE_STALL_PATIENCE_MS_V1} from '../🗃️archive-load-host/🟦️.ts';
import {channelLabel,throwOnFault} from '../🧯️reply-faults/🟦️.ts';
import {assertReplayReplyMatches,encodeReplayCommandBody} from '../📜️replay-coverage-wire/🟦️.ts';
import {ownCoverageFrames,readCoverage,type CoveragePort,type Identity,type Scope} from './🟦️.ts';
import policy from './🔣️.json' with {type:'json'};

/** 🚚️ Runs one native ordinary-frame job at a time and publishes indices only after every acknowledgement. */
export class ReplayCoverageClient {
 private readonly ledger:ReplyLedger;
 private readonly instanceId:number;
 private readonly appId:string;
 constructor(ledger:ReplyLedger,instanceId:number,appId:string){this.ledger=ledger;this.instanceId=instanceId;this.appId=appId;}
 async read(documentId:string,inspectionOperation:number,frames:readonly Uint8Array[],signal?:AbortSignal,progress?:(completed:number,total:number|null)=>void):Promise<readonly number[]>{
  signal?.throwIfAborted();
  if(!Number.isSafeInteger(inspectionOperation)||inspectionOperation<0||!Number.isInteger(this.instanceId)||this.instanceId<0||this.instanceId>0xffffffff||!Array.isArray(frames)||frames.length>policy.maximumFrames)throw Error('replay coverage: invalid inspection or frame count');
  encodeReplayCommandBody({kind:'begin',document:documentId,inspection:BigInt(inspectionOperation),frameCount:1,totalBytes:1n});
  let bytes=0,eligibleBytes=0;const eligible:number[]=[];
  for(let index=0;index<frames.length;index++){
   const frame=frames[index]!;
   if(!(frame instanceof Uint8Array)||!(frame.buffer instanceof ArrayBuffer)||frame.length===0||frame.length>policy.maximumFrameBytes)throw Error('replay coverage: invalid ordinary frame');
   if(documentBackboneHasOrdinaryMutationsV1(frame)){eligible.push(index);eligibleBytes+=frame.length;}
   bytes+=frame.length;if(!Number.isSafeInteger(bytes)||bytes>policy.maximumTotalBytes)throw Error('replay coverage: total input bound');
  }
  const total=eligibleBytes+eligible.length,covered:number[]=[];let completed=0;progress?.(0,total);
  for(const index of eligible){
   signal?.throwIfAborted();const original=frames[index]!,copy=new Uint8Array(original.length);
   for(let offset=0;offset<original.length;offset+=policy.maximumAppendBytes){signal?.throwIfAborted();copy.set(original.subarray(offset,offset+policy.maximumAppendBytes),offset);if((offset/policy.maximumAppendBytes)%16===15)await new Promise<void>(resolve=>setTimeout(resolve,0));}
   signal?.throwIfAborted();if(!documentBackboneHasOrdinaryMutationsV1(copy))throw Error('replay coverage: input changed during snapshot');const identity:Identity={instance:this.instanceId,document:documentId,witness:inspectionOperation},watch=archiveStallWatchV1(ARCHIVE_STALL_PATIENCE_MS_V1),label=channelLabel('readDocumentReplayCoverage',this.appId);
   const send=async(action:ReplayCommandBody):Promise<ReplayReplyBody>=>{
    const seq=BigInt(this.ledger.nextSeq()),command={...action,seq} as ReplayCommand;
    const frames=await watch.bound(this.ledger.send({ReplayCoverage:{seq,action}}));throwOnFault(frames,label);
    const replies=frames.filter(frame=>'ReplayCoverage' in frame),frame=replies[0];if(replies.length!==1||!frame||!('ReplayCoverage' in frame))throw Error(label+': expected one exact replay reply');
    const found=frame.ReplayCoverage,reply={...found.reply,seq:found.in_reply_to} as ReplayReply;assertReplayReplyMatches(command,reply,1);return found.reply;
   };
   const from=(reply:ReplayReplyBody):Scope=>({...identity,operation:reply.operation,generation:reply.generation});
   const port:CoveragePort={
    begin:async input=>{const reply=await send({kind:'begin',document:input.document,inspection:BigInt(input.witness),frameCount:input.frameCount,totalBytes:BigInt(input.totalBytes)});return {scope:from(reply)};},
    append:async input=>{const reply=await send({kind:'append',operation:input.scope.operation,generation:input.scope.generation,ordinal:input.ordinal,offset:input.offset,frameBytes:input.total,chunk:input.bytes});if(reply.kind!=='append')throw Error('replay coverage: append reply mismatch');return {scope:from(reply),acceptedBytes:reply.acceptedBytes};},
    seal:async input=>({scope:from(await send({kind:'seal',operation:input.scope.operation,generation:input.scope.generation}))}),
    poll:async input=>{const reply=await send({kind:'poll',operation:input.scope.operation,generation:input.scope.generation});if(reply.kind!=='poll')throw Error('replay coverage: poll reply mismatch');return {scope:from(reply),state:reply.state};},
    read:async input=>{const reply=await send({kind:'read',operation:input.scope.operation,generation:input.scope.generation,offset:input.offset,maximumItems:input.maximumItems});if(reply.kind!=='read')throw Error('replay coverage: page reply mismatch');return {scope:from(reply),offset:reply.offset,indices:reply.indices,nextOffset:reply.offset+reply.indices.length,done:reply.done};},
    cancel:async input=>({scope:from(await send({kind:'cancel',operation:input.scope.operation,generation:input.scope.generation}))}),
    acknowledge:async input=>({scope:from(await send({kind:'acknowledge',operation:input.scope.operation,generation:input.scope.generation}))}),
   };
   const result=await readCoverage(port,identity,ownCoverageFrames([copy],signal),{signal,staged:accepted=>progress?.(completed+accepted,total),progress:()=>progress?.(completed+original.length,total)});
   if(result.length===1&&result[0]===0)covered.push(index);else if(result.length!==0)throw Error('replay coverage: unexpected native ordinal');
   completed+=original.length+1;progress?.(completed,total);
  }
  return covered;
 }
}
