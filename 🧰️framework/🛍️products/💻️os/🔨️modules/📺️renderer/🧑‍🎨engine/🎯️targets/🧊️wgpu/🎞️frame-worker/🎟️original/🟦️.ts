import { OriginalOperationSource, originalReceiptFromWit, type OriginalOperationAdmission, type OriginalOperationReceipt, type OriginalOperationTurn, type OriginalWireReceipt } from "../../../../../../../../../🔨️modules/🎭️actor/📦️packages/🟦️typescript/🎟️retained-turn/🟦️.ts";
import type { OriginalBootstrapOwner } from "../../../../../../../../../🔨️modules/🎭️actor/🎟️retained-turn/🏛️bootstrap/🟦️.ts";
import type { FrameTurnOwner } from "../../🧵️frame-turn-scheduler/🟦️.ts";
import { OriginalReceiptQueue } from "./📮️receipts/🟦️.ts";
/** 🧠️ Retains the exact memory exported by the initialized renderer instance. */
export function rendererMemoryFromInit(output:unknown):WebAssembly.Memory{const memory=output&&typeof output==="object"?(output as {memory?:unknown}).memory:undefined;if(!(memory instanceof WebAssembly.Memory))throw Error("original-frame.memory-refused");return memory}
/** 🎟️ The actual browser native owner consumes only the initiating scalar input and returns its inline raw tuple. */
export interface OriginalBrowserFrameAdmissionNative {
 admitOriginalFrame(operation:bigint,generation:bigint,epoch:bigint,items:number,copy:number,capacity:number,release:number,depth:number,fuel:bigint,deadline:bigint):boolean;
 originalFrameReceiptScalar(index:number):bigint;
 originalFrameReceiptRefusal():number;
}
/** 🎟️ The finished frame Worker adds every turn after admission to the bootstrap's admission-only surface. */
export interface OriginalBrowserFrameNative extends OriginalBrowserFrameAdmissionNative {
 succeedOriginalFrame(operation:bigint,generation:bigint,epoch:bigint,items:number,copy:number,capacity:number,release:number,depth:number,fuel:bigint,deadline:bigint,successor:bigint,nextItems:number,nextCopy:number,nextCapacity:number,nextRelease:number,nextDepth:number,nextFuel:bigint):number;
 originalFrameOutputLength():number;
 originalFrameOutputByte(index:number):number;
 acknowledgeOriginalFrameOutput(operation:bigint,generation:bigint,epoch:bigint,items:number,copy:number,capacity:number,release:number,depth:number,fuel:bigint,deadline:bigint):boolean;
 tick(timestamp:number,sequence:bigint,presentation:bigint,operation:bigint,generation:bigint,epoch:bigint,items:number,copy:number,capacity:number,release:number,depth:number,fuel:bigint,deadline:bigint,cancelled:boolean):number;
 assetDecodeStep(operation:bigint,generation:bigint,epoch:bigint,items:number,copy:number,capacity:number,release:number,depth:number,fuel:bigint,deadline:bigint):number;
 closeOriginalFrame(operation:bigint,generation:bigint,epoch:bigint,items:number,copy:number,capacity:number,release:number,depth:number,fuel:bigint,deadline:bigint):boolean;
 closeOriginalFrameContext(operation:bigint,generation:bigint,epoch:bigint,items:number,copy:number,capacity:number,release:number,depth:number,fuel:bigint,deadline:bigint):boolean;
}
export interface OriginalBrowserFrameFailure {readonly kind:"failure";readonly format:"pack";readonly bytes:Uint8Array}
/** 🧵️ One same-worker source retains original business authority independently of input presentation counters. */
export class OriginalBrowserFrameSource {
 readonly source:OriginalOperationSource;readonly #returned:OriginalReceiptQueue<OriginalOperationReceipt>;#nativeFailure:unknown;#receiptFailure:unknown;#outputAcknowledgement=false;#closed=false;#closing=false;#successor:OriginalOperationAdmission|undefined;#succession:Promise<void>|undefined;#successionWait:FrameTurnOwner|undefined;#successionRefusal:unknown;#wake:(()=>void)|undefined;
 #admission:OriginalBrowserFrameAdmissionNative;#frame:OriginalBrowserFrameNative|undefined;
 readonly owner:OriginalBootstrapOwner;readonly admission:OriginalOperationAdmission;readonly memory:WebAssembly.Memory;
 constructor(native:OriginalBrowserFrameAdmissionNative|OriginalBrowserFrameNative,owner:OriginalBootstrapOwner,admission:OriginalOperationAdmission,clock:()=>bigint,memory:WebAssembly.Memory){this.owner=owner;this.admission=admission;this.memory=memory;if(!(memory instanceof WebAssembly.Memory))throw Error("original-frame.memory-refused");this.#admission=native;this.#frame="tick" in native?native:undefined;this.source=new OriginalOperationSource(admission,clock);this.#returned=new OriginalReceiptQueue(receipts=>this.owner.receiveBatch(this.admission,receipts))}
 receiptReady(owner:FrameTurnOwner):boolean{if(!this.#returned.ready||this.#succession)return false;if(this.#receiptFailure!==undefined||this.#returned.failure!==undefined)return true;if(this.source.lowWater&&!this.#outputAcknowledgement&&!this.#closing){if(this.#successionWait!==undefined){if(this.#successionWait!==owner)return false;this.#successionWait=undefined;try{this.source.requireStock(this.#successionRefusal)}catch(failure){this.#receiptFailure=failure}return true}this.#succession=this.#renew(owner).catch(failure=>{this.#receiptFailure=failure}).finally(()=>{this.#succession=undefined;this.#wake?.()});return false}return true}
 setReceiptWake(wake:()=>void):void{this.#wake=wake;this.#returned.setWake(wake)}
 /** 🔗️ The bootstrap's entry moves into the finished Worker, which continues the same admitted Source. */
 attach(native:OriginalBrowserFrameNative):void{this.#admission=native;this.#frame=native}
 #native():OriginalBrowserFrameNative{if(this.#frame===undefined)throw Error("original-frame.native-unattached");return this.#frame}
 get nativeFailure():unknown{return this.#nativeFailure}
 get receiptFailure():unknown{return this.#receiptFailure??this.#returned.failure}
 operationClockUs():bigint{return this.source.operationClockUs()}
 #input(turn:OriginalOperationTurn):[bigint,bigint,bigint,number,number,number,number,number,bigint,bigint]{const input=turn.input,g=input.grant;return[input.operation,input.generation,input.epoch,g.maximumItems,g.maximumCopyBytes,g.maximumCapacityBytes,g.maximumReleaseBytes,g.maximumDepth,BigInt(turn.fuel),turn.deadlineUs]}
 #receive(turn:OriginalOperationTurn,successor?:OriginalOperationAdmission,blocked=false):void{
  const scalar=(index:number):bigint=>this.#admission.originalFrameReceiptScalar(index);
  if(scalar(3)!==turn.input.operation||scalar(4)!==turn.deadlineUs||scalar(5)!==BigInt(turn.fuel)){const failure=Error("original-frame.native-work-mismatch");this.#receiptFailure=failure;throw failure;}
  const raw:OriginalWireReceipt={input:{operation:scalar(0),generation:scalar(1),epoch:scalar(2),grant:{maximumItems:scalar(6),maximumCopyBytes:scalar(7),maximumCapacityBytes:scalar(8),maximumReleaseBytes:scalar(9),maximumDepth:scalar(10)}},spent:{copiedItems:scalar(11),copiedBytes:scalar(12),retainedCapacityBytes:scalar(13),releasedBytes:scalar(14)}};
  let receipt=originalReceiptFromWit(raw,scalar(15));try{if(successor){if(receipt.spent.copiedItems!==1||receipt.spent.retainedCapacityBytes!==0||receipt.spent.releasedBytes!==0||receipt.workUnitsSpent!==1)throw Error("original-frame.succession-unproven");receipt={...receipt,successor:successor.operation};this.source.succeed(receipt,successor)}else this.source.receive(receipt)}catch(original){this.#receiptFailure=original;throw original}this.#returned.enqueue(receipt);
  if(this.#admission.originalFrameReceiptRefusal()!==0&&!blocked){this.#receiptFailure=raw;throw Error("original-frame.native-authority-refused")}
 }
 async #renew(owner:FrameTurnOwner):Promise<void>{
  await this.#returned.drain();if(this.#closing)return;
  try{this.#successor??=await this.owner.succeed(this.admission)}catch(refusal){this.#successionRefusal=refusal;this.#successionWait=owner;return}
  if(this.#closing)return;
  const successor=this.#successor,quote=this.source.quoteSuccession(successor,0),turn=this.source.issue(),g=quote.grant;
  let status:number;try{status=this.#native().succeedOriginalFrame(...this.#input(turn),quote.successor,g.maximumItems,g.maximumCopyBytes,g.maximumCapacityBytes,g.maximumReleaseBytes,g.maximumDepth,BigInt(quote.fuel));}catch(failure){this.source.holdNativeRefusal(failure);throw failure}
  if(status<0||status>3||!Number.isInteger(status))throw Error("original-frame.succession-status-refused");
  this.#receive(turn,status===1?successor:undefined,status===2);await this.#returned.drain();
  if(status===1){this.#successor=undefined;this.#successionRefusal=undefined;this.#successionWait=undefined}else{this.#successionRefusal=Error(status===2?"original-frame.succession-blocked":"original-frame.succession-stock-short");this.#successionWait=owner}
 }
 #call<T>(produce: (turn: OriginalOperationTurn) => T): T {
  if(this.#returned.failure!==undefined)throw this.#returned.failure;
  if(!this.#returned.ready)throw Error("original-frame.receipt-window-full");
  const turn = this.source.issue();
  let result: T;
  try {
   result = produce(turn);
  } catch (original) {
   if (this.#nativeFailure === undefined) this.#nativeFailure = original;
   try { this.#receive(turn); } catch (receipt) { this.#receiptFailure = receipt; }
   throw original;
  }
  this.#receive(turn);
  return result;
 }
 async admit():Promise<void>{for(;;){const ready=this.#call(turn=>this.#admission.admitOriginalFrame(...this.#input(turn)));await this.#returned.drain();if(ready)return;await new Promise<void>(resolve=>setTimeout(resolve,0));}}
 tick(timestamp:number,sequence:bigint,presentation:bigint):string|OriginalBrowserFrameFailure|undefined{
  if(this.#receiptFailure!==undefined)throw this.#receiptFailure;if(this.#closed||this.#nativeFailure!==undefined)throw Error("original-frame.source-held");
  if(this.#outputAcknowledgement){const complete=this.#call(turn=>this.#native().acknowledgeOriginalFrameOutput(...this.#input(turn)));if(complete)this.#outputAcknowledgement=false;return undefined}
  const status=this.#call(turn=>this.#native().tick(timestamp,sequence,presentation,...this.#input(turn),turn.cancelled));if(status===0)return undefined;if(status!==1&&status!==2)throw Error("original-frame.output-state-refused");
  const length=this.#native().originalFrameOutputLength();if(!Number.isSafeInteger(length)||length<0)throw Error("original-frame.output-length-refused");const bytes=new Uint8Array(length);for(let index=0;index<length;index++){const byte=this.#native().originalFrameOutputByte(index);if(!Number.isInteger(byte)||byte<0||byte>255)throw Error("original-frame.output-byte-refused");bytes[index]=byte;}
  this.#outputAcknowledgement=true;if(status===2)return{kind:"failure",format:"pack",bytes};return new TextDecoder("utf-8",{fatal:true}).decode(bytes);
 }

 /** 📡️ Decoder polls spend the same admitted source and return fixed semantic scalar status. */
 assetDecode():{kind:"pending"|"idle"|"published"|"cancelled"|"fault";pending:boolean}|undefined{
  if(this.#receiptFailure!==undefined)throw this.#receiptFailure;if(this.#closed||this.#nativeFailure!==undefined)throw Error("original-frame.source-held");
  if(this.#outputAcknowledgement)return undefined;
  const raw=this.#call(turn=>this.#native().assetDecodeStep(...this.#input(turn)));
  if(!Number.isSafeInteger(raw)||raw<0||raw>12||(raw&7)>4)throw Error("original-frame.decoder-status-refused");
  const kinds=["pending","idle","published","cancelled","fault"] as const;
  return{kind:kinds[raw&7]!,pending:(raw&8)!==0};
 }

 /** ♻️ Original child aliases, failure publication and native authorities finish before this exact parent admission returns. */
 async close(): Promise<void> {
  if (this.#closed) return;
  this.#closing = true;
  await this.#succession;
  const native = this.#native();
  this.source.cancel();
  await this.#returned.drain();
  for (;;) {
   const complete = this.#call(turn => native.closeOriginalFrame(...this.#input(turn)));
   await this.#returned.drain();
   if (complete) break;
   await new Promise<void>(resolve => setTimeout(resolve, 0));
  }
  for (;;) {
   const complete = this.#call(turn => native.closeOriginalFrameContext(...this.#input(turn)));
   await this.#returned.drain();
   if (complete) break;
   await new Promise<void>(resolve => setTimeout(resolve, 0));
  }
  this.source.close();
  await this.owner.returnClosed(this.admission, true);
  this.#closed = true;
 }
}
