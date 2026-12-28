import { createReadStream, createWriteStream, readFileSync, openSync, readSync, closeSync } from "node:fs";
import { Readable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { createGunzip } from "node:zlib";
import { join } from "node:path";
const root="/Users/ueli/Documents/process.semio-tech.com/🔌️plugin-modules/🏭️process", out=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/PROCESS-END-TO-END/🗑️generated/retirement-core.wasm";
const manifest=JSON.parse(readFileSync(join(root,"semio_hub_process_component.core.wasm.pack.json"),"utf8"));
async function* parts(){for(const part of manifest.parts) yield* createReadStream(join(root,part.file));}
await pipeline(Readable.from(parts()),createGunzip(),createWriteStream(out));
const fd=openSync(out,"r");
function read(pos,n){const b=Buffer.alloc(n);const count=readSync(fd,b,0,n,pos);return b.subarray(0,count)}
function uleb(buf,pos){let n=0,shift=0,b;do{b=buf[pos++];if(b===undefined)throw Error("truncated leb");n+=(b&127)*2**shift;shift+=7}while(b&128);return [n,pos]}
let pos=8,found=false;const wanted=new Set([439495,440076,436825,436425,436424,435642,439378,439374,439373,440072,440131,446900,32755,16515,42383,42874,35306,34763,34762,40347,41065,49841,49840,41090,41147,60926]);
while(true){const head=read(pos,12);if(!head.length)break;const id=head[0];const [len,start]=uleb(head,1);pos+=start;if(id===0){const h=read(pos,128),[n,k]=uleb(h,0),name=h.subarray(k,k+n).toString();if(name==="name"){found=true;const data=read(pos+k+n,len-k-n);let at=0;while(at<data.length){let sid=data[at++],[size,next]=uleb(data,at);at=next;const end=at+size;if(sid===1){let [count,off]=uleb(data,at);for(let i=0;i<count;i++){let [index,a]=uleb(data,off),[length,b]=uleb(data,a);if(wanted.has(index))console.log(index,data.subarray(b,b+length).toString());off=b+length;}}at=end;}}}pos+=len;}
closeSync(fd);console.log(found?"name section found":"no name section");
