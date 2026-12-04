/** 🧾️ Decodes a bounded native actor header and its SRE1 escrow snapshot. */
import {decodeEscrowSnapshot,type EscrowSnapshot} from "../🪙️escrow/🟦️.ts";

export type DecodedActorReceipt = Readonly<{kind:number;flags:number;refusal:number;words:readonly bigint[];headerPointer:number;headerLength:number;escrowPointer:number;escrowLength:number;escrow:EscrowSnapshot}>;
function actorReceiptDecoderFactory(decodeEscrow:typeof decodeEscrowSnapshot){
const invalid=():never=>{throw Error("original-actor.guarded-receipt-refused")};

function decodeActorReceiptWithEscrow(memory:Uint8Array,word:bigint):DecodedActorReceipt{
 if(!(memory instanceof Uint8Array)||typeof word!=="bigint"||word<0n||word>0xffffffffffffffffn)invalid();const headerPointer=Number(word&0xffffffffn),headerLength=Number(word>>32n);if(headerPointer===0||!(headerLength===144||headerLength===152)||headerPointer+headerLength>memory.length)invalid();
 const view=new DataView(memory.buffer,memory.byteOffset,memory.byteLength),p=headerPointer;if(memory[p]!==83||memory[p+1]!==65||memory[p+2]!==67||memory[p+3]!==51||memory[p+7]!==0)invalid();const kind=memory[p+4]!,flags=memory[p+5]!,refusal=memory[p+6]!;if(refusal>8)invalid();
 const valid=kind===7?headerLength===144&&(flags===0||flags===2)&&refusal===0:kind===6?headerLength===144&&flags===0&&refusal===0:kind===1?headerLength===144&&flags<=1:kind===2?headerLength===144&&flags<=2:kind===3?(headerLength===144||headerLength===152)&&flags===0&&(headerLength===144||memory.subarray(p+144,p+152).every(v=>v===0)):kind===4?headerLength===144&&(flags===0||flags===2||flags===3):kind===5?headerLength===152&&[0,2,3,4,6,7].includes(flags)&&refusal===0:false;if(!valid)invalid();
 if(kind===5){const pointer=view.getUint32(p+144,true),length=view.getUint32(p+148,true);if(flags&1?pointer===0||length===0:pointer!==0||length!==0)invalid()}
 const escrowPointer=view.getUint32(p+136,true),escrowLength=view.getUint32(p+140,true);if(escrowPointer===0||escrowLength<48||(escrowLength-48)%184!==0||(escrowLength-48)/184>32||escrowPointer+escrowLength>memory.length)invalid();const words:bigint[]=[];for(let i=0;i<16;i++)words.push(view.getBigUint64(p+8+i*8,true));const escrow=decodeEscrow(memory.subarray(escrowPointer,escrowPointer+escrowLength));return{kind,flags,refusal,words,headerPointer,headerLength,escrowPointer,escrowLength,escrow};
}
return decodeActorReceiptWithEscrow;
}
/** 🔍️ Checks loan extents and codec; the caller must authenticate exposure and handback. */
export const decodeActorReceiptWithEscrow=actorReceiptDecoderFactory(decodeEscrowSnapshot);
function actorBootstrapDecoderFactory(decodeActor:typeof decodeActorReceiptWithEscrow){
 const invalid=():never=>{throw Error("original-actor.bootstrap-receipt-refused")};
 function span(memory:Uint8Array,word:bigint,length:number,magic:readonly number[]):number{if(!(memory instanceof Uint8Array)||typeof word!=="bigint"||word<0n||word>0xffffffffffffffffn||Number(word>>32n)!==length)invalid();const p=Number(word&0xffffffffn);if(!p||p+length>memory.length||magic.some((v,i)=>memory[p+i]!==v))invalid();return p}
 function decodeActorBootstrapReceipt(memory:Uint8Array,word:bigint){const p=span(memory,word,304,[83,65,66,49,1,0,48,1]),view=new DataView(memory.buffer,memory.byteOffset,memory.byteLength),w=Array.from({length:37},(_,i)=>view.getBigUint64(p+8+i*8,true));const budget=w.slice(0,19),actual=w.slice(19,24),prepaid=w.slice(24,29),held=w.slice(29,34),sequence=w[34]!,returnedSequence=w[35]!,statusWord=w[36]!,status=Number(statusWord&255n),phase=Number((statusWord>>8n)&255n),refusal=Number(statusWord>>32n);if(budget.slice(0,5).some(v=>v===0n)||budget[18]!>1n||budget[16]!>budget[5]!||budget[17]!>budget[4]!||budget.slice(11,16).some((v,i)=>v>budget[6+i]!)||!sequence||returnedSequence>=sequence||phase>4||(statusWord&0xffff0000n)!==0n||refusal>8||!((status===0&&refusal===0&&phase===0)||(status===1&&refusal===0&&phase>0)||(status===2&&refusal>0))||((returnedSequence===0n)!==prepaid.every(v=>v===0n))||held.some((v,i)=>v!==[1n,2n,0n,0n,1n][i]))invalid();const fresh=actual.map((v,i)=>v-prepaid[i]!);if(fresh.some(v=>v<0n)||fresh[0]!<38n||fresh[1]!<304n||fresh[4]!<38n||budget[15]===0n||fresh.slice(0,4).some((v,i)=>v+held[i]!>budget[11+i]!)||fresh[4]!+held[4]!>budget[16]!)invalid();return{budget,actual,prepaid,held,fresh,sequence,returnedSequence,status,phase,refusal,headerPointer:p,headerLength:304}}
 function decodeActorBootstrapTransition(memory:Uint8Array,word:bigint){const p=span(memory,word,200,[83,66,84,49,1,0,200,0]),receipt=decodeActor(memory,(144n<<32n)|BigInt(p+8)),view=new DataView(memory.buffer,memory.byteOffset,memory.byteLength),returned=Array.from({length:6},(_,i)=>view.getBigUint64(p+152+i*8,true));if(![1,3].includes(receipt.kind)||returned[0]===0n||returned.slice(1).some((v,i)=>v!==[1n,2n,0n,0n,1n][i]))invalid();return{receipt,returnedSequence:returned[0]!,prepaid:returned.slice(1),headerPointer:p,headerLength:200}}
 return{decodeActorBootstrapReceipt,decodeActorBootstrapTransition};
}
/** 🌱️ Checks bootstrap words without treating decoded values as issuer authority. */
export const {decodeActorBootstrapReceipt,decodeActorBootstrapTransition}=actorBootstrapDecoderFactory(decodeActorReceiptWithEscrow);
/** 🧵️ Embeds this decoder beside the escrow decoder in generated worker source. */
export function actorReceiptDecoderSource():string{return `const decodeActorReceiptWithEscrow=(${actorReceiptDecoderFactory.toString()})(decodeEscrowSnapshot);const {decodeActorBootstrapReceipt,decodeActorBootstrapTransition}=(${actorBootstrapDecoderFactory.toString()})(decodeActorReceiptWithEscrow)`}
