/** 📖️ One signed actor reads an original only through its bound Store frontier. */
import { canvasOriginalRequest, type OriginalReadReceipt, type OriginalReadSink } from "../../🖼️canvas-original/🟦️.ts";
import type { ReservationHub } from "../🧩️hub/🟦️.ts";
import type { ReservationSession } from "../🗃️state/🟦️.ts";
import type { BrowserActorChildValue } from "@semio-tech/framework-plugin/browser-bundle/child";
type Entry = { owner:bigint; openRequest:bigint; operationId:string; clientInstanceId:string; documentId:string; bindingGeneration:bigint; child:object; expected:Uint8Array; latest:OriginalReadReceipt|null; opened:number|null; pending:{offset:number;length:number}|null; closing:boolean; verified:number; total:number; sink:OriginalReadSink; wake?:()=>void; reconciliation?:PromiseWithResolvers<Uint8Array> };
let nextOwner=0n;
const object=(v:unknown):Record<string,unknown>|null=>v!==null&&typeof v==="object"&&!Array.isArray(v)?v as Record<string,unknown>:null;
const word=(v:unknown):bigint|null=>typeof v==="bigint"&&v>=0n&&v<=0xffffffffffffffffn?v:typeof v==="number"&&Number.isSafeInteger(v)&&v>=0?BigInt(v):null;
const number=(v:unknown):number|null=>{const n=typeof v==="bigint"?Number(v):v;return typeof n==="number"&&Number.isSafeInteger(n)&&n>=0?n:null;};
const bytes=(v:unknown):Uint8Array|null=>v instanceof Uint8Array?v:Array.isArray(v)&&v.every(b=>Number.isInteger(b)&&b>=0&&b<=255)?Uint8Array.from(v):null;
const failure=(code:number)=>Uint8Array.of(5,code);
const errorCode=(code:string)=>({InvalidRequest:0,StaleFrontier:1,Unavailable:2,Corrupt:3,Canceled:4} as Record<string,number>)[code]??8;
function pending(e:Entry):Uint8Array {const b=new Uint8Array(25),v=new DataView(b.buffer);v.setBigUint64(1,e.owner,true);v.setBigUint64(9,BigInt(e.verified),true);v.setBigUint64(17,BigInt(e.total),true);return b;}
function opened(e:Entry):Uint8Array {const b=new Uint8Array(49),v=new DataView(b.buffer);b[0]=1;v.setBigUint64(1,e.owner,true);v.setBigUint64(9,BigInt(e.opened!),true);b.set(e.expected,17);return b;}
function page(e:Entry,offset:number,data:readonly number[]):Uint8Array {const b=new Uint8Array(19+data.length),v=new DataView(b.buffer);b[0]=2;v.setBigUint64(1,e.owner,true);v.setBigUint64(9,BigInt(offset),true);v.setUint16(17,data.length,true);b.set(data,19);return b;}
function closed(e:Entry):Uint8Array {const b=new Uint8Array(9);b[0]=4;new DataView(b.buffer).setBigUint64(1,e.owner,true);return b;}
function reconciled(openRequest: bigint): Uint8Array {
 const receipt = new Uint8Array(9);
 receipt[0] = 6;
 new DataView(receipt.buffer).setBigUint64(1, openRequest, true);
 return receipt;
}

declare module "../🧩️hub/🟦️.ts" { interface ReservationCollaborators { originals: ReservationOriginalReads } }
/** 🪪️ A caller-provided digest is checked against the trusted Hub result, never used as proof. */
export class ReservationOriginalReads {
 private readonly session:ReservationSession; private entry:Entry|null=null;
 private readonly hub:ReservationHub;
 constructor(hub:ReservationHub){this.hub=hub;this.session=hub.session;this.session.abort.signal.addEventListener("abort",()=>this.cancel(),{once:true});}
 private scope(e:Entry){return {...this.session.scope,clientInstanceId:e.clientInstanceId,operationId:e.operationId};}
 private sameBinding(e:Entry){return this.session.child===e.child&&this.session.documentBindingGeneration===e.bindingGeneration&&this.session.artifact.openClientInstanceId===e.clientInstanceId&&this.session.scope.documentId===e.documentId;}
 private valid(e:Entry){return !this.session.closed&&!this.session.abort.signal.aborted&&this.sameBinding(e);}
 private cancel(){const e=this.entry;if(!e)return;this.entry=null;e.reconciliation?.resolve(failure(5));e.wake?.();canvasOriginalRequest({kind:"canvas-original-cancel",...this.scope(e)},e.sink);}
 private beginClose(entry: Entry): void {
  if (entry.closing) return;
  entry.closing = true;
  entry.latest = null;
  canvasOriginalRequest({kind:"canvas-original-cancel",...this.scope(entry)},entry.sink);
 }
 private receive(entry: Entry, message: OriginalReadReceipt): void {
  if (this.entry !== entry) return;
  if (!(entry.reconciliation ? this.sameBinding(entry) : this.valid(entry))) { this.cancel(); return; }
  if (entry.closing && (message.kind === "progress" || message.kind === "opened" || message.kind === "page")) return;
  if (entry.reconciliation) {
   this.entry = null;
   const receipt = message.kind === "closed" ? reconciled(entry.openRequest) : failure(message.kind === "failed" ? errorCode(message.code) : 2);
   entry.reconciliation.resolve(receipt);
  } else {
   entry.latest = message;
  }
  entry.wake?.();
 }
 private abandon(entry: Entry): Promise<Uint8Array> {
  if (entry.reconciliation) return entry.reconciliation.promise;
  const reconciliation = Promise.withResolvers<Uint8Array>();
  entry.reconciliation = reconciliation;
  const latest = entry.latest;
  if (latest?.kind === "closed" || latest?.kind === "failed" || latest?.kind === "missing") this.receive(entry, latest);
  else this.beginClose(entry);
  return reconciliation.promise;
 }
 async handle(raw:BrowserActorChildValue,retiring=false):Promise<BrowserActorChildValue|null>{
  const effect=object(raw);if(!effect||typeof effect.tag!=="string"||!effect.tag.startsWith("document-original-" )||effect.tag.startsWith("document-original-upload-"))return null;
  const data=object(effect.val),req=word(data?.req);if(!data||req===null)throw new Error("signed-original-read.invalid-request");
  if(retiring){const entry=this.entry;if(effect.tag!=="document-original-abandon"||!entry||!this.sameBinding(entry)||entry.openRequest!==word(data.openReq))throw new Error("signed-original-read.retirement-refused");}
  else {this.hub.backbone.assertDocumentOwnerCurrent();if(this.session.documentBinding===null||!this.session.documentBackboneReady)throw new Error("signed-original-read.document-unavailable");}
  let result:Uint8Array;
  if(effect.tag==="document-original-open"){
   const expected=bytes(data.expectedHash),clientInstanceId=this.session.artifact.openClientInstanceId,child=this.session.child;
   if(this.entry)result=failure(6);else if(req===0n||!clientInstanceId||!child||data.documentId!==this.session.scope.documentId||typeof data.link!=="string"||!data.link||!expected||expected.length!==32||nextOwner===0xffffffffffffffffn)result=failure(0);
   else {
    const owner=++nextOwner,entry:Entry={owner,openRequest:req,operationId:"signed-read-"+owner.toString(),clientInstanceId,documentId:this.session.scope.documentId,child,bindingGeneration:this.session.documentBindingGeneration,expected:expected.slice(),latest:null,opened:null,pending:null,closing:false,verified:0,total:0,sink:message=>this.receive(entry,message)};
    this.entry=entry;
    canvasOriginalRequest({kind:"canvas-original-open",...this.scope(entry),linkId:data.link},entry.sink);
    if(entry.latest?.kind==="failed"){result=failure(errorCode(entry.latest.code));this.entry=null;}else result=pending(entry);
   }
  } else if(effect.tag==="document-original-abandon") {
   const entry = this.entry;
   result = entry && (retiring ? this.sameBinding(entry) : this.valid(entry)) && entry.openRequest === word(data.openReq) ? await this.abandon(entry) : failure(5);
  } else {
   const e=this.entry,owner=word(data.owner);
   if(!e||!this.valid(e)||owner!==e.owner)result=failure(5);
   else if(effect.tag==="document-original-poll"){
    if(e.latest===null && (e.opened===null||e.pending!==null||e.closing))await new Promise<void>(resolve=>{const finish=()=>{clearTimeout(timer);e.wake=undefined;resolve();};const timer=setTimeout(finish,250);e.wake=finish;});
    if(this.entry!==e){result=failure(5);}
    else if(!this.valid(e)){this.cancel();result=failure(5);}
    else {
     const message=e.latest;e.latest=null;
     if(message?.kind==="progress"&&!e.closing&&e.opened===null&&message.verified>=e.verified&&message.verified<=message.total&&(e.total===0||e.total===message.total)){e.verified=message.verified;e.total=message.total;result=pending(e);}
     else if(message?.kind==="opened"&&!e.closing&&e.opened===null){
      if(!Number.isSafeInteger(message.length)||message.length<0||message.hash.length!==32||message.hash.some((b,i)=>b!==e.expected[i])){this.cancel();result=failure(7);}
      else if(e.total!==0&&e.total!==message.length){this.cancel();result=failure(8);}
      else {e.opened=message.length;e.total=message.length;e.verified=message.length;result=opened(e);}
     }
     else if(message?.kind==="page"&&!e.closing&&e.pending?.offset===message.offset&&e.pending.length===message.bytes.length){e.pending=null;result=page(e,message.offset,message.bytes);}
     else if(message?.kind==="missing"&&!e.closing&&e.opened===null){this.entry=null;result=Uint8Array.of(3,Number(message.linkKnown));}
     else if(message?.kind==="closed"&&e.closing){this.entry=null;result=closed(e);}
     else if(message?.kind==="failed"){this.entry=null;result=failure(errorCode(message.code));}
     else if(message!==null){this.cancel();result=failure(8);}
     else result=e.opened!==null&&e.pending===null&&!e.closing?opened(e):pending(e);
    }
   } else if(effect.tag==="document-original-read"){
    const offset=number(data.offset),length=number(data.length);
    if(e.opened===null||e.pending!==null||e.closing)result=failure(6);
    else if(offset===null||length===null||length<1||length>16384||offset>e.opened||length>e.opened-offset)result=failure(0);
    else {e.pending={offset,length};canvasOriginalRequest({kind:"canvas-original-read",...this.scope(e),offset,length},e.sink);result=pending(e);}
   } else if(effect.tag==="document-original-close"){
    this.beginClose(e);result=pending(e);
   } else throw new Error("signed-original-read.invalid-effect");
  }
  return {tag:"document-original-completed",val:{req,outcome:{tag:"ok",val:result}}} as BrowserActorChildValue;
 }
}
