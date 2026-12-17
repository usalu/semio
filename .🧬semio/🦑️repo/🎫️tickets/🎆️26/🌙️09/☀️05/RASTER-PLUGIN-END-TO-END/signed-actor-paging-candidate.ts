import { createHash } from "node:crypto";

export type Owner=Readonly<{scope:Readonly<{spaceId:string;documentId:string}>;verifiedSurfaceId:string;appChannelVersion:number;activationGeneration:string;instanceId:number;surfaceRevision:number;actionSequence:number;clientInstanceId:string}>;
export type Frame={kind:"begin";owner:Owner;totalBytes:number}|{kind:"page";owner:Owner;offset:number;bytes:readonly number[]}|{kind:"finish";owner:Owner;sha256:string}|{kind:"abort";owner:Owner};
const keys:readonly (keyof Owner)[]=["verifiedSurfaceId","appChannelVersion","activationGeneration","instanceId","surfaceRevision","actionSequence","clientInstanceId"];
const same=(a:Owner,b:Owner)=>a.scope.spaceId===b.scope.spaceId&&a.scope.documentId===b.scope.documentId&&keys.every(k=>a[k]===b[k]);

/** 🧪️ Ticket-only ordering model; it does not mint real worker authority or allocate a guest operation. */
export class CandidatePagedCommand{
 private active:{owner:Owner;total:number;parts:Uint8Array[];offset:number}|null=null;
 private last=0;
 begin(owner:Owner,total:number):void{
  if(this.active||!Number.isSafeInteger(total)||total<1||total>8388608||owner.actionSequence<=this.last)throw Error("begin");
  this.active={owner:{...owner,scope:{...owner.scope}},total,parts:[],offset:0};
 }
 page(owner:Owner,offset:number,bytes:readonly number[]):number{
  const a=this.active;if(!a||!same(a.owner,owner)||!Number.isSafeInteger(offset)||offset!==a.offset||bytes.length!==Math.min(4096,a.total-a.offset)||bytes.some(x=>!Number.isInteger(x)||x<0||x>255))throw Error("page");
  a.parts.push(Uint8Array.from(bytes));a.offset+=bytes.length;return a.offset;
 }
 finish(owner:Owner,digest:string):Uint8Array{
  const a=this.active;if(!a||!same(a.owner,owner)||a.offset!==a.total||!/^[0-9a-f]{64}$/.test(digest))throw Error("finish");
  const out=new Uint8Array(a.total);let offset=0;for(const part of a.parts){out.set(part,offset);offset+=part.length}
  if(createHash("sha256").update(out).digest("hex")!==digest)throw Error("digest");
  this.active=null;this.last=owner.actionSequence;return out;
 }
 abort(owner:Owner):void{const a=this.active;if(!a||!same(a.owner,owner))throw Error("abort");this.active=null;this.last=owner.actionSequence;}
 otherAction(sequence:number):void{if(this.active||sequence<=this.last)throw Error("fifo");this.last=sequence;}
 pendingBytes():number{return this.active?.offset??0}
}
