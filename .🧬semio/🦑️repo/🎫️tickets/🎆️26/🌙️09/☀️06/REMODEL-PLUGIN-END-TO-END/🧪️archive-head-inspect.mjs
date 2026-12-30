import { readFile } from "node:fs/promises";
import { blake3 } from "@noble/hashes/blake3.js";
import { createHash } from "node:crypto";
const eq = (a,b) => Buffer.from(a).equals(Buffer.from(b));
const H = b => Buffer.from(blake3(b));
const crcTable = Array.from({length:256},(_,i) => { let x=i; for(let j=0;j<8;j++) x=(x>>>1)^((x&1)?0x82f63b78:0); return x>>>0; });
function crc32c(b) { let x=0xffffffff; for(const c of b) x=(x>>>8)^crcTable[(x^c)&255]; return (x^0xffffffff)>>>0; }
function varint(b,c) { let n=0n; for(let i=0n;i<10n;i++) {if(c.p>=b.length) throw Error("truncated varint"); const x=b[c.p++]; n|=BigInt(x&127)<<(7n*i); if(!(x&128)) {if(n>BigInt(Number.MAX_SAFE_INTEGER)) throw Error("length overflow"); return Number(n)} } throw Error("varint overflow"); }
function field(b,c) {const n=varint(b,c), p=c.p; c.p+=n; if(c.p>b.length) throw Error("truncated field"); return b.subarray(p,c.p)}
for(const path of process.argv.slice(2)) {
 const b=await readFile(path); const c={p:1}; if(b[0]!==1) throw Error("archive version"); const pack=field(b,c), spr=field(b,c); const count=varint(b,c); for(let i=0;i<count;i++){varint(b,c);for(let j=0;j<11;j++)field(b,c)} if(c.p!==b.length) throw Error("archive trailing bytes");
 let chain=H(spr.subarray(0,32)), pending=[chain], prefix=[], transitions=[], others=[], atHead=0, head=null, edits=0, p=32; const kinds={};
 while(p<spr.length) { const start=p, v={p}; const n=varint(spr,v); p=v.p; const end=p+n, tail=end+8; if(n<2||tail>spr.length||spr.readUInt32LE(end+4)!==tail-start||spr.readUInt32LE(end)!==crc32c(spr.subarray(p,end))) throw Error("invalid frame at "+start); const kind=spr[p], flags=spr[p+1], payload=spr.subarray(p+2,end); if(flags&1) throw Error("compressed record"); kinds[kind]=(kinds[kind]||0)+1; if(kind===12){chain=H(Buffer.concat(pending));pending=[chain]}else{pending.push(H(spr.subarray(start,tail))); if(kind===1)prefix=[H(Buffer.concat(pending))]; if(kind===4){edits++;prefix.push(H(Buffer.concat(pending)))} if(kind===0x43)transitions.push(H(payload)); if([0x41,0x42,0x45].includes(kind))others.push(H(payload)); if(kind===0x46){head={payload,frame:tail-start}; atHead=others.length}} p=tail; }
 let result={path,sha256:createHash("sha256").update(b).digest("hex"),archive:b.length,pack:pack.length,spr:spr.length,members:count,kinds};
 if(head){const h=head.payload; if(h.length<81||h[0]!==1) throw Error("head encoding"); const e=Number(h.readBigUInt64LE(1)), t=Number(h.readBigUInt64LE(9)), state=h.subarray(81), posLen=Number(state.readBigUInt64LE(44)); if(!prefix[e]||t>transitions.length||52+posLen>state.length) throw Error("head range"); const position=JSON.parse(state.subarray(52,52+posLen)); const stateHash=eq(H(state),h.subarray(49,81)); const binding=eq(H(Buffer.concat([prefix[e],...transitions.slice(0,t),...others])),h.subarray(17,49)); Object.assign(result,{headFrame:head.frame,headPayload:h.length,state:state.length,position:posLen,snapshot:state.length-52-posLen,foldVersion:state.readUInt32LE(0),through:Number(state.readBigUInt64LE(4)),headEdits:e,headTransitions:t,laterEdits:edits-e,laterTransitions:transitions.length-t,positionFields:position,stateHash,binding,otherRecordsAfterHead:others.length-atHead,current:stateHash&&binding&&others.length===atHead&&state.readUInt32LE(0)===1&&transitions.length===t}); }
 console.log(JSON.stringify(result));
}
