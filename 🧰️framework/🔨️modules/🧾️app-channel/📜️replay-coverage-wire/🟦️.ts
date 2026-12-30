/** 📜️ Standalone replay coverage inner payloads; no AppChannel tag is registered here. */
import {readVarintU64Exact,writeVarintU64Exact} from '../../📡️replication/📦️packages/🟦️typescript/🟦️.ts';
import policy from '../🧮️replay-coverage/🔣️.json' with {type:'json'};
import wire from './📐️policy.json' with {type:'json'};

import type {ReplayKind,ReplayState,ReplayCommand,ReplayReply,ReplayCommandBody,ReplayReplyBody} from '../../🪢️wire-contracts/🟦️.ts';
export type {ReplayKind,ReplayState,ReplayCommand,ReplayReply,ReplayCommandBody,ReplayReplyBody} from '../../🪢️wire-contracts/🟦️.ts';
type BodyScope={operation:bigint;generation:bigint};
/** 📏️ Maximum encoded action body before the outer sequence and length. */
export const REPLAY_COVERAGE_MAXIMUM_BODY_BYTES=wire.maximumBodyBytes;
const kinds=wire.kinds as readonly ReplayKind[], states=wire.states as readonly ReplayState[];
const MAX_U64=0xffffffffffffffffn, MAX_DOCUMENT_BYTES=wire.maximumDocumentBytes;
const fail=(reason:string):never=>{throw Error('replay coverage wire: '+reason)};
function exact(value:unknown):bigint{if(typeof value!=='bigint'||value<0n||value>MAX_U64)return fail('u64 out of range');return value;}
function bounded(value:unknown,min:number,max:number):number{if(typeof value!=='number'||!Number.isSafeInteger(value)||value<min||value>max)return fail('integer out of range');return value;}
function write(out:number[],value:bigint):void{writeVarintU64Exact(out,exact(value));}
function read(bytes:Uint8Array,pos:[number]):bigint{const start=pos[0],value=readVarintU64Exact(bytes,pos);if(pos[0]-start>1&&bytes[pos[0]-1]===0)return fail('noncanonical varint');return value;}
function number(bytes:Uint8Array,pos:[number],min:number,max:number):number{const value=read(bytes,pos);if(value>BigInt(max)||value<BigInt(min))return fail('integer out of range');return Number(value);}
function blob(out:number[],bytes:Uint8Array):void{write(out,BigInt(bytes.length));for(const byte of bytes)out.push(byte);}
function readBlob(bytes:Uint8Array,pos:[number],min:number,max:number):Uint8Array{const length=number(bytes,pos,min,max),end=pos[0]+length;if(end>bytes.length)return fail('truncated bytes');const result=bytes.slice(pos[0],end);pos[0]=end;return result;}
function document(value:string):Uint8Array{if(typeof value!=='string')return fail('invalid document');const bytes=new TextEncoder().encode(value);if(!bytes.length||bytes.length>MAX_DOCUMENT_BYTES||new TextDecoder('utf-8',{fatal:true,ignoreBOM:true}).decode(bytes)!==value)return fail('invalid document');return bytes;}
function tag(kind:ReplayKind):number{const value=kinds.indexOf(kind);if(value<0)return fail('unknown kind');return value;}
function kind(bytes:Uint8Array,pos:[number]):ReplayKind{const value=bytes[pos[0]++];if(value===undefined||value>=kinds.length)return fail('unknown kind');return kinds[value]!;}
function finish(bytes:Uint8Array,pos:[number]):void{if(pos[0]!==bytes.length)fail('trailing bytes');}
function scope(out:number[],value:BodyScope):void{write(out,value.operation);write(out,value.generation);}
function readScope(bytes:Uint8Array,pos:[number]):BodyScope{return {operation:read(bytes,pos),generation:read(bytes,pos)};}
function appendFields(value:{ordinal:number;offset:number;frameBytes:number;chunk:Uint8Array}):void{bounded(value.ordinal,0,policy.maximumFrames-1);bounded(value.frameBytes,1,policy.maximumFrameBytes);bounded(value.offset,0,value.frameBytes-1);if(!(value.chunk instanceof Uint8Array)||!value.chunk.length||value.chunk.length>policy.maximumAppendBytes||value.chunk.length>value.frameBytes-value.offset)fail('invalid append chunk');}
function page(value:{offset:number;indices:readonly number[];done:boolean}):void{bounded(value.offset,0,policy.maximumFrames);if(!Array.isArray(value.indices)||value.indices.length>policy.maximumPageIndices||value.offset+value.indices.length>policy.maximumFrames||typeof value.done!=='boolean'||(!value.done&&value.indices.length===0))fail('invalid page');let previous=-1;for(const index of value.indices){bounded(index,0,policy.maximumFrames-1);if(index<=previous)fail('unordered indices');previous=index;}}

function validateCommand(value:ReplayCommandBody):void{
 if('seq' in value)fail('sequence belongs to outer envelope');tag(value.kind);
 if(value.kind==='begin'){document(value.document);exact(value.inspection);bounded(value.frameCount,1,policy.maximumFrames);exact(value.totalBytes);if(value.totalBytes<BigInt(value.frameCount)||value.totalBytes>BigInt(policy.maximumTotalBytes)||value.totalBytes>BigInt(value.frameCount)*BigInt(policy.maximumFrameBytes))fail('invalid total extent');}
 else{exact(value.operation);exact(value.generation);if(value.kind==='append')appendFields(value);else if(value.kind==='read'){bounded(value.offset,0,policy.maximumFrames);bounded(value.maximumItems,1,policy.maximumPageIndices);}}
}
function validateReply(value:ReplayReplyBody):void{
 if('seq' in value)fail('sequence belongs to outer envelope');tag(value.kind);exact(value.operation);exact(value.generation);
 if(value.kind==='append')bounded(value.acceptedBytes,0,policy.maximumAppendBytes);
 else if(value.kind==='poll'){if(states.indexOf(value.state)<0)fail('invalid state');exact(value.completed);exact(value.total);if(value.completed>value.total)fail('invalid progress');}
 else if(value.kind==='read')page(value);
}

function encodeCommandBody(out:number[],value:ReplayCommandBody):void{
 validateCommand(value);out.push(tag(value.kind));
 if(value.kind==='begin'){blob(out,document(value.document));write(out,value.inspection);write(out,BigInt(value.frameCount));write(out,value.totalBytes);}
 else{scope(out,value);if(value.kind==='append'){write(out,BigInt(value.ordinal));write(out,BigInt(value.offset));write(out,BigInt(value.frameBytes));blob(out,value.chunk);}else if(value.kind==='read'){write(out,BigInt(value.offset));write(out,BigInt(value.maximumItems));}}
}
function decodeCommandBody(bytes:Uint8Array,pos:[number]):ReplayCommandBody{
 const name=kind(bytes,pos);let value:ReplayCommandBody;
 if(name==='begin'){const documentBytes=readBlob(bytes,pos,1,MAX_DOCUMENT_BYTES);let doc:string;try{doc=new TextDecoder('utf-8',{fatal:true,ignoreBOM:true}).decode(documentBytes);}catch{return fail('invalid document UTF-8')}value={kind:name,document:doc,inspection:read(bytes,pos),frameCount:number(bytes,pos,1,policy.maximumFrames),totalBytes:read(bytes,pos)};}
 else{const base=readScope(bytes,pos);if(name==='append')value={kind:name,...base,ordinal:number(bytes,pos,0,policy.maximumFrames-1),offset:number(bytes,pos,0,policy.maximumFrameBytes-1),frameBytes:number(bytes,pos,1,policy.maximumFrameBytes),chunk:readBlob(bytes,pos,1,policy.maximumAppendBytes)};else if(name==='read')value={kind:name,...base,offset:number(bytes,pos,0,policy.maximumFrames),maximumItems:number(bytes,pos,1,policy.maximumPageIndices)};else value={kind:name,...base};}
 validateCommand(value);return value;
}
function encodeReplyBody(out:number[],value:ReplayReplyBody):void{
 validateReply(value);out.push(tag(value.kind));scope(out,value);
 if(value.kind==='append')write(out,BigInt(value.acceptedBytes));
 else if(value.kind==='poll'){out.push(states.indexOf(value.state));write(out,value.completed);write(out,value.total);}
 else if(value.kind==='read'){write(out,BigInt(value.offset));write(out,BigInt(value.indices.length));for(const index of value.indices)write(out,BigInt(index));out.push(value.done?1:0);}
}
function decodeReplyBody(bytes:Uint8Array,pos:[number]):ReplayReplyBody{
 const name=kind(bytes,pos),base=readScope(bytes,pos);let value:ReplayReplyBody;
 if(name==='append')value={kind:name,...base,acceptedBytes:number(bytes,pos,0,policy.maximumAppendBytes)};
 else if(name==='poll'){const state=bytes[pos[0]++];if(state===undefined||state>=states.length)return fail('invalid state');value={kind:name,...base,state:states[state]!,completed:read(bytes,pos),total:read(bytes,pos)};}
 else if(name==='read'){const offset=number(bytes,pos,0,policy.maximumFrames),count=number(bytes,pos,0,policy.maximumPageIndices),indices:number[]=[];for(let i=0;i<count;i++)indices.push(number(bytes,pos,0,policy.maximumFrames-1));const terminal=bytes[pos[0]++];if(terminal!==0&&terminal!==1)return fail('invalid terminal flag');value={kind:name,...base,offset,indices,done:terminal===1};}
 else value={kind:name,...base};validateReply(value);return value;
}
function checkBody(bytes:Uint8Array,start:number):void{if(!(bytes instanceof Uint8Array)||bytes.length-start>REPLAY_COVERAGE_MAXIMUM_BODY_BYTES)fail('invalid or oversized body');}
/** 📦️ Encodes an exact sequence and a length-bounded action body. */
export function encodeReplayEnvelope(seq:bigint,body:Uint8Array):Uint8Array{
 if(!(body instanceof Uint8Array)||body.length===0||body.length>REPLAY_COVERAGE_MAXIMUM_BODY_BYTES)fail('invalid body extent');
 const prefix:number[]=[];write(prefix,seq);write(prefix,BigInt(body.length));const result=new Uint8Array(prefix.length+body.length);result.set(prefix);result.set(body,prefix.length);return result;
}
/** 📦️ Reads an exact sequence and complete bounded action body without copying it. */
export function decodeReplayEnvelope(bytes:Uint8Array,pos:[number]):{seq:bigint;body:Uint8Array}{
 const seq=read(bytes,pos),length=number(bytes,pos,1,REPLAY_COVERAGE_MAXIMUM_BODY_BYTES),end=pos[0]+length;
 if(end!==bytes.length)fail('truncated or trailing envelope');const body=bytes.subarray(pos[0],end);pos[0]=end;return {seq,body};
}
/** 📤️ Encodes an action body without an outer sequence. */
export function encodeReplayCommandBody(value:ReplayCommandBody):Uint8Array{const out:number[]=[];encodeCommandBody(out,value);if(out.length>REPLAY_COVERAGE_MAXIMUM_BODY_BYTES)fail('oversized body');return Uint8Array.from(out);}
/** 📥️ Decodes exactly one action body without an outer sequence. */
export function decodeReplayCommandBody(bytes:Uint8Array):ReplayCommandBody{checkBody(bytes,0);const pos:[number]=[0],value=decodeCommandBody(bytes,pos);finish(bytes,pos);return value;}
/** 📤️ Encodes a reply body without an outer sequence. */
export function encodeReplayReplyBody(value:ReplayReplyBody):Uint8Array{const out:number[]=[];encodeReplyBody(out,value);if(out.length>REPLAY_COVERAGE_MAXIMUM_BODY_BYTES)fail('oversized body');return Uint8Array.from(out);}
/** 📥️ Decodes exactly one reply body without an outer sequence. */
export function decodeReplayReplyBody(bytes:Uint8Array):ReplayReplyBody{checkBody(bytes,0);const pos:[number]=[0],value=decodeReplyBody(bytes,pos);finish(bytes,pos);return value;}
/** 📤️ Encodes one complete sequence and command for standalone interoperability. */
export function encodeReplayCommand(value:ReplayCommand):Uint8Array{const {seq,...body}=value,out:number[]=[];write(out,seq);const start=out.length;encodeCommandBody(out,body as ReplayCommandBody);if(out.length-start>REPLAY_COVERAGE_MAXIMUM_BODY_BYTES)fail('oversized body');return Uint8Array.from(out);}
/** 📥️ Decodes an exact sequence and command with the same body parser. */
export function decodeReplayCommand(bytes:Uint8Array):ReplayCommand{if(!(bytes instanceof Uint8Array))return fail('invalid byte source');const pos:[number]=[0],seq=read(bytes,pos);checkBody(bytes,pos[0]);const body=decodeCommandBody(bytes,pos);finish(bytes,pos);return {...body,seq} as ReplayCommand;}
/** 📤️ Encodes one complete sequence and reply for standalone interoperability. */
export function encodeReplayReply(value:ReplayReply):Uint8Array{const {seq,...body}=value,out:number[]=[];write(out,seq);const start=out.length;encodeReplyBody(out,body as ReplayReplyBody);if(out.length-start>REPLAY_COVERAGE_MAXIMUM_BODY_BYTES)fail('oversized body');return Uint8Array.from(out);}
/** 📥️ Decodes an exact sequence and reply with the same body parser. */
export function decodeReplayReply(bytes:Uint8Array):ReplayReply{if(!(bytes instanceof Uint8Array))return fail('invalid byte source');const pos:[number]=[0],seq=read(bytes,pos);checkBody(bytes,pos[0]);const body=decodeReplyBody(bytes,pos);finish(bytes,pos);return {...body,seq} as ReplayReply;}
/** 🔒️ Matches a reply to the exact command and its bounded request extent. */
export function assertReplayReplyMatches(command:ReplayCommand,reply:ReplayReply,frameCount?:number):void{
 const {seq:commandSeq,...commandBody}=command,{seq:replySeq,...replyBody}=reply;exact(commandSeq);exact(replySeq);validateCommand(commandBody as ReplayCommandBody);validateReply(replyBody as ReplayReplyBody);if(command.kind!==reply.kind||command.seq!==reply.seq)fail('reply sequence or kind mismatch');
 if(command.kind==='begin'){if(reply.operation!==command.seq)fail('begin operation mismatch');}
 else if(reply.operation!==command.operation||reply.generation!==command.generation)fail('reply scope mismatch');
 if(command.kind==='append'&&reply.kind==='append'&&reply.acceptedBytes>command.chunk.length)fail('acceptance exceeds chunk');
 if(command.kind==='read'&&reply.kind==='read'){if(reply.offset!==command.offset||reply.indices.length>command.maximumItems)fail('page request mismatch');if(frameCount!==undefined){bounded(frameCount,1,policy.maximumFrames);if(reply.indices.some(index=>index>=frameCount))fail('index exceeds frame count');}}
}
