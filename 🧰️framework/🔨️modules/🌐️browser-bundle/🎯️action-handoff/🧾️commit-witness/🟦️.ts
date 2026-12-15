/** 🧾️ Bounded DATA assembly for an operation-owned committed mutation witness. */
import {parseBrowserActorOperationStartV1, type BrowserActorOperationStartV1} from "../🟦️.ts";

export type CommittedMutationV1 = Readonly<{documentId:string; actor:string; mutationId:string}>;
export type CommitWitnessV1 = Readonly<BrowserActorOperationStartV1 & {items:readonly CommittedMutationV1[]; sha256:string}>;
export type CommitWitnessHashV1 = (bytes:Uint8Array)=>Promise<string>;
const MAX_FRAGMENTS=256, MAX_FRAGMENT_BYTES=4000, MAX_TOTAL_BYTES=1024000;
const assembled=new WeakSet<object>();
const object=(value:unknown,keys:readonly string[]):Record<string,unknown>=>{
 if(value===null||typeof value!=="object"||Array.isArray(value)||Object.getPrototypeOf(value)!==Object.prototype)throw Error("commit witness: object required");
 const row=value as Record<string,unknown>;if(Object.keys(row).sort().join(",")!==[...keys].sort().join(","))throw Error("commit witness: exact fields required");return row;
};
const integer=(value:unknown,max:number):number=>{if(typeof value!=="number"||!Number.isSafeInteger(value)||value<0||value>max)throw Error("commit witness: bounded integer required");return value;};
const identity=(row:Record<string,unknown>,expected:BrowserActorOperationStartV1):void=>{
 const actual=parseBrowserActorOperationStartV1({operationId:row.operationId,generation:row.generation});
 if(actual.operationId!==expected.operationId||actual.generation!==expected.generation)throw Error("commit witness: foreign operation");
};
/** 📥️ Retains exact ordered fragments and consumes one terminal, refusing partial or foreign claims. */
export class CommitWitnessAssemblerV1 {
 private readonly expected:BrowserActorOperationStartV1;
 private readonly fragments:Uint8Array[]=[];
 private total=0;
 private closed=false;
 private readonly hash:CommitWitnessHashV1;
 constructor(expected:BrowserActorOperationStartV1,hash:CommitWitnessHashV1){this.hash=hash;this.expected=parseBrowserActorOperationStartV1(expected);}
 fragment(value:unknown):void {
  if(this.closed)throw Error("commit witness: closed");
  const row=object(value,["version","kind","operationId","generation","index","bytes"]);identity(row,this.expected);
  if(row.version!==1||row.kind!=="fragment"||integer(row.index,MAX_FRAGMENTS-1)!==this.fragments.length||!Array.isArray(row.bytes)||row.bytes.length<1||row.bytes.length>MAX_FRAGMENT_BYTES||row.bytes.some(byte=>typeof byte!=="number"||!Number.isInteger(byte)||byte<0||byte>255))throw Error("commit witness: invalid fragment");
  if(this.total+row.bytes.length>MAX_TOTAL_BYTES)throw Error("commit witness: byte limit");
  const bytes=Uint8Array.from(row.bytes);this.fragments.push(bytes);this.total+=bytes.length;
 }
 async terminal(value:unknown):Promise<CommitWitnessV1>{
  if(this.closed)throw Error("commit witness: closed");this.closed=true;
  const row=object(value,["version","kind","operationId","generation","fragments","totalBytes","committedCount","outcome","coverage","sha256"]);identity(row,this.expected);
  if(row.version!==1||row.kind!=="terminal"||row.outcome!=="complete"||row.coverage!=="complete"||integer(row.fragments,MAX_FRAGMENTS)!==this.fragments.length||integer(row.totalBytes,MAX_TOTAL_BYTES)!==this.total||typeof row.sha256!=="string"||!/^[a-f0-9]{64}$/u.test(row.sha256))throw Error("commit witness: incomplete terminal");
  const count=integer(row.committedCount,Math.floor(MAX_TOTAL_BYTES/15)),bytes=new Uint8Array(this.total);let offset=0;
  for(const fragment of this.fragments){bytes.set(fragment,offset);offset+=fragment.length;}this.fragments.length=0;
  if(await this.hash(bytes.slice())!==row.sha256)throw Error("commit witness: digest mismatch");
  const decoder=new TextDecoder("utf-8",{fatal:true,ignoreBOM:true}),items:CommittedMutationV1[]=[],seen=new Set<string>();offset=0;
  const read=():string=>{if(offset+4>bytes.length)throw Error("commit witness: truncated length");const length=new DataView(bytes.buffer,bytes.byteOffset+offset,4).getUint32(0,false);offset+=4;if(!length||length>bytes.length-offset)throw Error("commit witness: invalid field extent");const text=decoder.decode(bytes.subarray(offset,offset+length));offset+=length;return text;};
  while(offset<bytes.length){const item=Object.freeze({documentId:read(),actor:read(),mutationId:read()}),key=JSON.stringify(item);if(seen.has(key))throw Error("commit witness: duplicate mutation");seen.add(key);items.push(item);}
  if(items.length!==count)throw Error("commit witness: count mismatch");
  const result=Object.freeze({...this.expected,items:Object.freeze(items),sha256:row.sha256});assembled.add(result);return result;
 }
}

export type ObservedCommitBatchV1 = Readonly<{socket:object; batchId:number; envelopes:readonly CommittedMutationV1[]; accepted:boolean; persisted:boolean; rejected:boolean}>;
/** 🔎️ Compares complete DATA to observed batches. Socket provenance and acknowledgement truth belong to the caller. */
export function observedCommittedWitnessV1(witness:CommitWitnessV1,socket:object,batches:readonly ObservedCommitBatchV1[]):boolean {
 if(!assembled.has(witness)||witness.items.length===0)return false;
 const ids=new Map<string,number>(),batchIds=new Set<number>();
 for(const batch of batches){if(batch.socket!==socket||!Number.isSafeInteger(batch.batchId)||batch.batchId<0||!batch.accepted||!batch.persisted||batch.rejected)continue;if(batchIds.has(batch.batchId))return false;batchIds.add(batch.batchId);for(const item of batch.envelopes){const key=JSON.stringify([item.documentId,item.actor,item.mutationId]);ids.set(key,(ids.get(key)??0)+1);}}
 return witness.items.every(item=>ids.get(JSON.stringify([item.documentId,item.actor,item.mutationId]))===1);
}
