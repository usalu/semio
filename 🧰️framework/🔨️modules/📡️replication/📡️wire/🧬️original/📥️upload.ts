/** 📥️ Bounded document-original upload messages for one authenticated socket. */
import { parseOriginalWireJson as parse } from "./🔤️json.ts";

export type Frontier = {document_id:string;head_edit_ordinal:number;head_edit_id:string;last_commit_seq:number;chain_hash:readonly number[]};
export type UploadClient = {OriginalUploadOpen:{request_id:number;frontier:Frontier;length:number;media_type:string}} | {OriginalUploadPage:{request_id:number;offset:number;bytes:number[]}} | {OriginalUploadCommit:{request_id:number}} | {OriginalUploadCancel:{request_id:number}};
export type ErrorCode = "InvalidRequest"|"StaleFrontier"|"Unavailable"|"Corrupt"|"Canceled";
export type UploadServer = {OriginalUploadOpened:{request_id:number}} | {OriginalUploadAccepted:{request_id:number;next_offset:number}} | {OriginalUploadCommitted:{request_id:number;length:number;hash:number[]}} | {OriginalUploadClosed:{request_id:number}} | {OriginalUploadError:{request_id:number;code:ErrorCode}};
const obj=(v:unknown,keys:string[]):v is Record<string,any>=>typeof v==="object"&&v!==null&&!Array.isArray(v)&&Object.keys(v).length===keys.length&&keys.every(k=>Object.hasOwn(v,k));
const uint=(v:unknown):v is number=>typeof v==="number"&&Number.isSafeInteger(v)&&v>=0;
const octets=(v:unknown,min:number,max:number):v is number[]=>Array.isArray(v)&&v.length>=min&&v.length<=max&&v.every(x=>Number.isInteger(x)&&x>=0&&x<=255);
const frontier=(v:unknown):v is Frontier=>obj(v,["document_id","head_edit_ordinal","head_edit_id","last_commit_seq","chain_hash"])&&typeof v.document_id==="string"&&typeof v.head_edit_id==="string"&&uint(v.head_edit_ordinal)&&uint(v.last_commit_seq)&&octets(v.chain_hash,32,32);
const one=(v:unknown):[string,any]|undefined=>{if(typeof v!=="object"||v===null||Array.isArray(v)||Object.keys(v).length!==1)return;return Object.entries(v)[0] as [string,any]};
/** 📥️ Parses and validates a closed client upload message. */
export function decodeUploadClient(text:string):UploadClient|undefined{const x=parse(text),entry=one(x);if(!entry)return;const [k,v]=entry;switch(k){case "OriginalUploadOpen":if(obj(v,["request_id","frontier","length","media_type"])&&uint(v.request_id)&&frontier(v.frontier)&&uint(v.length)&&v.length>0&&v.length<=1048576&&typeof v.media_type==="string"&&v.media_type.length<=127&&/^[A-Za-z0-9!#$&^_.+\-]+\/[A-Za-z0-9!#$&^_.+\-]+$/.test(v.media_type))return x as UploadClient;break;case "OriginalUploadPage":if(obj(v,["request_id","offset","bytes"])&&uint(v.request_id)&&uint(v.offset)&&octets(v.bytes,1,16384))return x as UploadClient;break;case "OriginalUploadCommit":case "OriginalUploadCancel":if(obj(v,["request_id"])&&uint(v.request_id))return x as UploadClient;}return}
/** 📥️ Parses and validates a closed server upload message. */
export function decodeUploadServer(text:string):UploadServer|undefined{const x=parse(text),entry=one(x);if(!entry)return;const [k,v]=entry;switch(k){case "OriginalUploadOpened":case "OriginalUploadClosed":if(obj(v,["request_id"])&&uint(v.request_id))return x as UploadServer;break;case "OriginalUploadAccepted":if(obj(v,["request_id","next_offset"])&&uint(v.request_id)&&uint(v.next_offset))return x as UploadServer;break;case "OriginalUploadCommitted":if(obj(v,["request_id","length","hash"])&&uint(v.request_id)&&uint(v.length)&&v.length>0&&v.length<=1048576&&octets(v.hash,32,32))return x as UploadServer;break;case "OriginalUploadError":if(obj(v,["request_id","code"])&&uint(v.request_id)&&["InvalidRequest","StaleFrontier","Unavailable","Corrupt","Canceled"].includes(v.code))return x as UploadServer;}return}
/** 📤️ Serializes a validated upload control. */
export function encodeUploadClient(v:UploadClient):string|undefined{const s=JSON.stringify(v);return decodeUploadClient(s)?s:undefined}
/** 📤️ Serializes a validated upload response. */
export function encodeUploadServer(v:UploadServer):string|undefined{const s=JSON.stringify(v);return decodeUploadServer(s)?s:undefined}
