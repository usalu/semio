import { readFile } from "node:fs/promises";
import { createHash } from "node:crypto";
const file = process.argv[2];
const bytes = await readFile(file);
const sha256 = createHash("sha256").update(bytes).digest("hex");
const extents = { "9abce65340695b128b190268a78b306e9a8340298fe58e6a1326cf94b85ba912": 8349011, "2385f0cd2c61548262012fd8823ee26137164fd9af0fc9603a72af3ab5c13f9e": 8154128 };
if (extents[sha256] !== bytes.length) throw Error("archive identity changed");
function varint(b,c){let n=0n;for(let i=0n;i<10n;i++){if(c.p>=b.length)throw Error("truncated varint");const x=b[c.p++];n|=BigInt(x&127)<<(7n*i);if(!(x&128)){if(n>BigInt(Number.MAX_SAFE_INTEGER))throw Error("overflow");return Number(n)}}throw Error("varint overflow")}
function field(b,c){const n=varint(b,c),p=c.p;c.p+=n;if(c.p>b.length)throw Error("truncated field");return b.subarray(p,c.p)}
function id(b,c){const t=b[c.p++];if(t===0)field(b,c);else if(t===1||t===3)varint(b,c);else if(t===2){varint(b,c);c.p+=16}else throw Error("id tag")}
function time(b,c){const t=b[c.p++];if(t===0)field(b,c);else if(t===1||t===2)varint(b,c);else throw Error("time tag")}
const table=Array.from({length:256},(_,i)=>{let x=i;for(let j=0;j<8;j++)x=(x>>>1)^((x&1)?0x82f63b78:0);return x>>>0});
function crc(b){let x=0xffffffff;for(const v of b)x=(x>>>8)^table[(x^v)&255];return(x^0xffffffff)>>>0}
if(bytes[0]!==1)throw Error("archive version");const c={p:1},pack=field(bytes,c),spr=field(bytes,c),members=varint(bytes,c);if(members!==0||c.p!==bytes.length)throw Error("archive members or tail");
let p=32;const edits=[],kinds={},append=[];
while(p<spr.length){const start=p,v={p},n=varint(spr,v);p=v.p;const end=p+n,tail=end+8;if(n<2||tail>spr.length||spr.readUInt32LE(end)!==crc(spr.subarray(p,end))||spr.readUInt32LE(end+4)!==tail-start)throw Error("invalid frame");const kind=spr[p],flags=spr[p+1];if(flags&1)throw Error("compressed frame");kinds[kind]=(kinds[kind]??0)+1;if(kind===4){const a=spr.subarray(p+2,end),d={p:0},format=a[d.p++],presence=a[d.p++];if(format!==2||presence&12)throw Error("unsupported edit");id(a,d);time(a,d);if(presence&1)id(a,d);if(presence&2)time(a,d);if(presence&64)field(a,d);if(presence&128)field(a,d);const line=a[d.p++];if(line===1)field(a,d);else if(line!==0)throw Error("line");const forwards=varint(a,d),prefixes={};let payloadBytes=0;for(let i=0;i<forwards;i++){const tag=a[d.p++];if(!(tag&3)||tag&~3)throw Error("op tag");if(tag&1)payloadBytes+=field(a,d).length;if(tag&2){const payload=field(a,d);payloadBytes+=payload.length;for(const name of ["appendContent","commitReconstruction","createStream","addStreamFrame"]){const n=Buffer.from(name);if(payload.length>=2+n.length&&payload[1]===n.length&&payload.subarray(2,2+n.length).equals(n)){prefixes[name]=(prefixes[name]??0)+1;if(name==="appendContent")append.push(payload.length);break}}}}const backwards=(presence&32)?varint(a,d):0;edits.push({frameBytes:tail-start,linePresent:line===1,forwards,backwards,payloadBytes,prefixes})}p=tail}
console.log(JSON.stringify({appendCount:append.length,appendPayloadBytes:append.reduce((a,b)=>a+b,0),appendWeightedBytes:append.reduce((a,b,i)=>a+b*(append.length-i-1),0),first36Bytes:append.slice(0,36).reduce((a,b)=>a+b,0),sha256,archiveBytes:bytes.length,packBytes:pack.length,sprBytes:spr.length,members,kinds,edits}));
