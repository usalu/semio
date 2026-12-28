import { createReadStream, readFileSync } from "node:fs";
import { Readable } from "node:stream";
import { createGunzip } from "node:zlib";
import { join } from "node:path";
import { createHash } from "node:crypto";
const root="/Users/ueli/Documents/process.semio-tech.com/🔌️plugin-modules/🏭️process", manifest=JSON.parse(readFileSync(join(root,"semio_hub_process_component.core.wasm.pack.json"),"utf8"));
async function* parts(){for(const part of manifest.parts) yield* createReadStream(join(root,part.file));}
const stream=Readable.from(parts()).pipe(createGunzip()), iterator=stream[Symbol.asyncIterator]();
let chunk=Buffer.alloc(0),i=0,offset=0;
async function fill(){while(i===chunk.length){const next=await iterator.next();if(next.done)throw Error("unexpected end");chunk=next.value;i=0}}
async function byte(){await fill();offset++;return chunk[i++]}
async function leb(){let v=0,shift=0,b;do{b=await byte();v+=(b&127)*2**shift;shift+=7}while(b&128);return v}
async function skip(n){while(n){await fill();const count=Math.min(n,chunk.length-i);i+=count;offset+=count;n-=count}}
async function bytes(n){const list=[];while(n){await fill();const count=Math.min(n,chunk.length-i);list.push(chunk.subarray(i,i+count));i+=count;offset+=count;n-=count}return Buffer.concat(list)}
async function text(){return (await bytes(await leb())).toString("utf8")}
async function limits(){const flags=await leb();await leb();if(flags&1)await leb()}
const header=await bytes(8);if(header.toString("hex")!=="0061736d01000000")throw Error("not core wasm");
let imported=0;const imports=[],exports=[];const targets=new Set([439495,440076,436825,436425,436424,435642,439378,439374,439373,440072,440131,446900,32755,16515,42383,42874,35306,34763,34762,40347,41065,49841,49840,41090,41147,60926]);const trapOffsets=[0xa90eb85,0x1e93f78];
while(true){let id;try{id=await byte()}catch{break}const size=await leb(),end=offset+size;if(id===2){const count=await leb();for(let n=0;n<count;n++){const mod=await text(),name=await text(),kind=await byte();if(kind===0){const type=await leb();imports.push({index:imported++,mod,name,type})}else if(kind===1){await byte();await limits()}else if(kind===2)await limits();else if(kind===3){await byte();await byte()}else if(kind===4){await byte();await leb()}else throw Error("unsupported import kind "+kind)}}else if(id===7){const count=await leb();for(let n=0;n<count;n++){const name=await text(),kind=await byte(),index=await leb();if(kind===0&&targets.has(index))exports.push({index,name})}}else if(id===10){const count=await leb();let matched=0;for(let n=0;n<count;n++){const len=await leb(),start=offset,index=imported+n;const selected=targets.has(index)||trapOffsets.some(x=>x>=start&&x<start+len);if(selected){const body=await bytes(len);for(const at of trapOffsets.filter(x=>x>=start&&x<start+len)){const rel=at-start;console.log(JSON.stringify({trapOffset:at,index,bodyStart:start,bodyBytes:len,relative:rel,bodySha256:createHash("sha256").update(body).digest("hex"),atHex:body.subarray(Math.max(0,rel-8),Math.min(body.length,rel+12)).toString("hex")}))}if(targets.has(index))matched++;}else await skip(len)}console.log(JSON.stringify({codeFunctions:count,matched}));}if(offset>end)throw Error("section overflow "+id);await skip(end-offset);}
console.log(JSON.stringify({importedFunctions:imported,targetImported:imports.filter(x=>targets.has(x.index)),exports}));
