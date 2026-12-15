import {decodeActorBootstrapReceipt,decodeActorReceiptWithEscrow,type DecodedActorReceipt} from "../../../../../../../../../../🔨️modules/🎭️actor/🎟️retained-turn/📤️receipt/🟦️.ts";
import type {OriginalOperationTurn} from "../../../../../../../../../../🔨️modules/🎭️actor/🎟️retained-turn/🟦️.ts";

/** 📤️ The renderer reclaims its own exposed guarded header. */
export interface GuardedFrameHeaderNative{releaseOriginalFrameHeader(pointer:number,length:number):boolean}
/** 🧾️ A refused loan retains decoded evidence or bounded untrusted actor words for its owner. */
export class GuardedFrameReceiptFailure<T=DecodedActorReceipt> extends Error{
 readonly receipt:T|undefined;readonly failures:readonly unknown[];readonly rawActorWords?:readonly bigint[];
 constructor(receipt:T|undefined,failures:readonly unknown[],rawActorWords?:readonly bigint[]){super("original-frame.guarded-receipt-refused",{cause:failures[0]});this.receipt=receipt;this.failures=failures;this.rawActorWords=rawActorWords;}
}
function rawActorWords(memory:Uint8Array,word:bigint):readonly bigint[]|undefined{const p=Number(word&0xffffffffn),length=Number(word>>32n);if(!p||(length!==144&&length!==152)||p+length>memory.length||memory[p]!==83||memory[p+1]!==65||memory[p+2]!==67||memory[p+3]!==51)return undefined;const view=new DataView(memory.buffer,memory.byteOffset,memory.byteLength);return Object.freeze(Array.from({length:16},(_,index)=>view.getBigUint64(p+8+index*8,true)));}
function receive<T>(native:GuardedFrameHeaderNative,memory:WebAssembly.Memory,word:bigint,decode:(memory:Uint8Array,word:bigint)=>T,validate:(receipt:T)=>void,capture?:typeof rawActorWords):T{
 if(typeof word!=="bigint"||word<0n||word>0xffffffffffffffffn)throw new GuardedFrameReceiptFailure(undefined,[Error("original-frame.invalid-header-loan")]);
 const pointer=Number(word&0xffffffffn),length=Number(word>>32n);let receipt:T|undefined,raw:readonly bigint[]|undefined;const failures:unknown[]=[];
 try{receipt=decode(new Uint8Array(memory.buffer),word);validate(receipt)}catch(error){failures.push(error);if(receipt===undefined&&capture)try{raw=capture(new Uint8Array(memory.buffer),word)}catch{}}
 try{if(native.releaseOriginalFrameHeader(pointer,length)!==true)throw Error("original-frame.header-return-refused");}catch(error){failures.push(error)}
 if(failures.length)throw new GuardedFrameReceiptFailure(receipt,failures,raw);return receipt!;
}
function issued(turn:OriginalOperationTurn):bigint[]{const input=turn.input,g=input.grant;return[input.operation,input.generation,input.epoch,input.operation,turn.deadlineUs,BigInt(turn.fuel),BigInt(g.maximumItems),BigInt(g.maximumCopyBytes),BigInt(g.maximumCapacityBytes),BigInt(g.maximumReleaseBytes),BigInt(g.maximumDepth)];}
function matchWords(actual:readonly bigint[],expected:readonly bigint[]):void{if(expected.some((value,index)=>actual[index]!==value))throw Error("original-frame.foreign-header");}
/** 🔐️ Decodes the native turn's already-exposed loan and returns its exact extent. Paid Source acceptance and issuer reconciliation remain separate. */
export function readGuardedFrameReceipt(native:GuardedFrameHeaderNative,memory:WebAssembly.Memory,turn:OriginalOperationTurn,word:bigint):DecodedActorReceipt{return receive(native,memory,word,decodeActorReceiptWithEscrow,receipt=>matchWords(receipt.words,issued(turn)),rawActorWords);}
/** 🌱️ Returns the bootstrap loan while retaining its actual, prepaid and held effects for later funded settlement. */
export function readGuardedFrameBootstrap(native:GuardedFrameHeaderNative,memory:WebAssembly.Memory,turn:OriginalOperationTurn,word:bigint):ReturnType<typeof decodeActorBootstrapReceipt>{return receive(native,memory,word,decodeActorBootstrapReceipt,receipt=>{if(turn.cancelled)throw Error("original-frame.foreign-header");const base=issued(turn);matchWords(receipt.budget,[...base,...base.slice(6,11),BigInt(turn.fuel),turn.deadlineUs,0n]);});}
/** 🔁️ Checks ordered bootstrap handbacks without treating them as issuer debits. */
export class GuardedFrameBootstrapSequence{
 #last:Readonly<{sequence:bigint;budget:readonly bigint[];fresh:readonly bigint[];held:readonly bigint[]}>|undefined;
 receive(native:GuardedFrameHeaderNative,memory:WebAssembly.Memory,turn:OriginalOperationTurn,word:bigint):ReturnType<typeof decodeActorBootstrapReceipt>{
  const receipt=readGuardedFrameBootstrap(native,memory,turn,word),last=this.#last,b=receipt.budget;let valid:boolean;
  if(!last)valid=receipt.sequence===1n&&receipt.returnedSequence===0n&&receipt.prepaid.every(value=>value===0n);
  else{const p=last.budget;valid=receipt.sequence===last.sequence+1n&&receipt.returnedSequence===last.sequence&&receipt.prepaid.every((value,index)=>value===last.held[index])&&[0,1,3,4].every(index=>b[index]===p[index])&&b[2]!>p[2]!&&b[10]!<=p[10]!&&[0,1,2,3].every(index=>b[index+6]!<=p[index+6]!-last.fresh[index]!-last.held[index]!)&&b[5]!<=p[5]!-last.fresh[4]!-last.held[4]!;}
  if(!valid)throw new GuardedFrameReceiptFailure(receipt,[Error("original-frame.bootstrap-sequence-refused")]);
  this.#last=Object.freeze({sequence:receipt.sequence,budget:Object.freeze([...receipt.budget]),fresh:Object.freeze([...receipt.fresh]),held:Object.freeze([...receipt.held])});return receipt;
 }
}
