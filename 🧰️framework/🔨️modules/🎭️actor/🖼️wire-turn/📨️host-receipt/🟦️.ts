/** 📨️ The exact terminal outcome of a typed operation's host document effect. */
export type HostReceipt={readonly receiver:number;readonly operation:bigint;readonly generation:bigint;readonly sequence:number;readonly attempt:number;readonly outcome:"ready"|"cancelled"|"fault"|"superseded"};
const magic=new TextEncoder().encode("semio.operation-document-outcome.v1\0");
const progressMagic=new TextEncoder().encode("semio.operation-document-progress.v1\0");
const cancelMagic=new TextEncoder().encode("semio.operation-document-cancel.v1\0");
const ackMagic=new TextEncoder().encode("semio.operation-document-outcome-ack.v1\0");
const outcomes=["ready","cancelled","fault","superseded"] as const;
/** 📤️ Encode a bounded receipt for the authenticated shell-message channel. */
function encode(receipt:HostReceipt,magic:Uint8Array):Uint8Array {
  const valid=(n:number,max:number)=>Number.isInteger(n)&&n>=0&&n<=max;
  if(!valid(receipt.receiver,0xffffffff)||!valid(receipt.sequence,0xffffffff)||!valid(receipt.attempt,255)||typeof receipt.operation!=="bigint"||typeof receipt.generation!=="bigint"||receipt.operation<0n||receipt.operation>0xffffffffffffffffn||receipt.generation<0n||receipt.generation>0xffffffffffffffffn||!outcomes.includes(receipt.outcome))throw new RangeError("invalid host receipt");
  const bytes=new Uint8Array(magic.length+26),view=new DataView(bytes.buffer,magic.length);bytes.set(magic);
  view.setUint32(0,receipt.receiver,true);view.setBigUint64(4,receipt.operation,true);view.setBigUint64(12,receipt.generation,true);view.setUint32(20,receipt.sequence,true);view.setUint8(24,receipt.attempt);view.setUint8(25,outcomes.indexOf(receipt.outcome));return bytes;
}
/** 📥️ Decode only the complete canonical receipt, preserving full identity width. */
function decode(bytes:Uint8Array,magic:Uint8Array):HostReceipt|null {
  if(bytes.length!==magic.length+26||!magic.every((byte,index)=>bytes[index]===byte))return null;
  const view=new DataView(bytes.buffer,bytes.byteOffset+magic.length,26),outcome=outcomes[view.getUint8(25)];
  return outcome===undefined?null:{receiver:view.getUint32(0,true),operation:view.getBigUint64(4,true),generation:view.getBigUint64(12,true),sequence:view.getUint32(20,true),attempt:view.getUint8(24),outcome};
}

/** 📨️ Send one host outcome to its guest. */
export function encodeHostReceipt(receipt:HostReceipt):Uint8Array{return encode(receipt,magic);}
/** 📥️ Admit one host outcome. */
export function decodeHostReceipt(bytes:Uint8Array):HostReceipt|null{return decode(bytes,magic);}
/** 🤝️ Acknowledge the exact host outcome after guest admission. */
export function encodeHostReceiptAck(receipt:HostReceipt):Uint8Array{return encode(receipt,ackMagic);}
/** 🧾️ Admit the guest acknowledgement of one host outcome. */
export function decodeHostReceiptAck(bytes:Uint8Array):HostReceipt|null{return decode(bytes,ackMagic);}

/** 🪪️ Original effect token retained by an authenticated cancellation. */
export type HostEffectToken=Omit<HostReceipt,"outcome">;
/** 🛑️ Encode a request to cancel this exact host effect. */
export function encodeHostCancel(token:HostEffectToken):Uint8Array{return encode({...token,outcome:"ready"},cancelMagic).slice(0,-1);}
/** 🎯️ Decode only the exact original effect token. */
export function decodeHostCancel(bytes:Uint8Array):HostEffectToken|null{if(bytes.length!==cancelMagic.length+25)return null;const full=new Uint8Array(bytes.length+1);full.set(bytes);const receipt=decode(full,cancelMagic);if(!receipt)return null;return {receiver:receipt.receiver,operation:receipt.operation,generation:receipt.generation,sequence:receipt.sequence,attempt:receipt.attempt};}

/** 📈️ Encode absolute work completed by the exact host effect. */
export function encodeHostProgress(token:HostEffectToken,completed:bigint):Uint8Array{if(typeof completed!=="bigint"||completed<0n||completed>0xffffffffffffffffn)throw new RangeError("invalid host progress");const identity=encodeHostCancel(token);const bytes=new Uint8Array(progressMagic.length+33);bytes.set(progressMagic);bytes.set(identity.subarray(cancelMagic.length),progressMagic.length);new DataView(bytes.buffer).setBigUint64(progressMagic.length+25,completed,true);return bytes;}
/** 📊️ Decode a complete exact-token host progress message. */
export function decodeHostProgress(bytes:Uint8Array):{token:HostEffectToken;completed:bigint}|null{if(bytes.length!==progressMagic.length+33||!progressMagic.every((byte,index)=>bytes[index]===byte))return null;const cancel=new Uint8Array(cancelMagic.length+25);cancel.set(cancelMagic);cancel.set(bytes.subarray(progressMagic.length,progressMagic.length+25),cancelMagic.length);const token=decodeHostCancel(cancel);return token?{token,completed:new DataView(bytes.buffer,bytes.byteOffset).getBigUint64(progressMagic.length+25,true)}:null;}

/** 🪪️ Names the complete original effect token without narrowing its integer identities. */
export function hostEffectKey(token:HostEffectToken):string{encodeHostCancel(token);return `${token.receiver}/${token.operation}/${token.generation}/${token.sequence}/${token.attempt}`;}
/** 🤝️ Matches the exact host outcome with the guest's acknowledgement. */
export function hostReceiptMatchesV1(request:Uint8Array,response:Uint8Array):boolean{const a=decodeHostReceipt(request),b=decodeHostReceiptAck(response);return a!==null&&b!==null&&hostEffectKey(a)===hostEffectKey(b)&&a.outcome===b.outcome;}
/** 📬️ Retains bounded effect custody through delivery and exact terminal settlement. */
export class HostEffectLedger{
 readonly #entries=new Map<string,{readonly controller:AbortController;claimed:boolean;settled:boolean;finished:boolean}>();
 readonly capacity:number;
 constructor(capacity=4096){
  if(!Number.isSafeInteger(capacity)||capacity<1)throw Error("host-effect.capacity");
  this.capacity=capacity;
 }
 #entry(key:string){
  const found=this.#entries.get(key);
  if(found)return found;
  if(this.#entries.size>=this.capacity){
   for(const [finishedKey,entry] of this.#entries){
    if(entry.finished){this.#entries.delete(finishedKey);break;}
   }
   if(this.#entries.size>=this.capacity)return undefined;
  }
  const entry={controller:new AbortController(),claimed:false,settled:false,finished:false};
  this.#entries.set(key,entry);
  return entry;
 }
 adopt(key:string):void{if(!this.#entry(key))throw Error("host-effect.capacity");}
 claim(key:string):boolean{this.adopt(key);const entry=this.#entries.get(key)!;if(entry.claimed||entry.settled)return false;entry.claimed=true;return true;}
 has(key:string):boolean{return this.#entries.has(key);}
 settled(key:string):boolean{return this.#entries.get(key)?.settled===true;}
 settle(key:string):void{const entry=this.#entries.get(key);if(!entry)throw Error("host-effect.unowned");entry.settled=true;}
 /** 🛑️ Admits exact-key cancellation even when delivery has yet to claim it. */
 admit(key:string):boolean{const entry=this.#entry(key);if(!entry)return false;entry.controller.abort();return true;}
 /** 📡️ Returns the cancellation signal held with this effect's custody. */
 signal(key:string):AbortSignal{this.adopt(key);return this.#entries.get(key)!.controller.signal;}
 /** 🏁️ Releases the capacity of an ended load when a later effect needs the slot. */
 finish(key:string):void{const entry=this.#entries.get(key);if(entry?.claimed)entry.finished=true;}
 retire():void{
  const entries=[...this.#entries.values()];
  this.#entries.clear();
  for(const entry of entries)entry.controller.abort();
 }
}
