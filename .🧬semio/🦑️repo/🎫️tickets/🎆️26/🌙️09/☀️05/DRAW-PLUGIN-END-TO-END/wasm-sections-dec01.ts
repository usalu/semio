/** 🧮️ Counts encoded WebAssembly section bytes in a retained component and embedded core modules. */
import {readFileSync} from "node:fs";
const bytes=readFileSync(Bun.argv[2]!);
function leb(offset:number):[number,number]{let value=0,shift=0;for(;;){const byte=bytes[offset++]!;value+=(byte&127)*2**shift;if(!(byte&128))return[value,offset];shift+=7;if(shift>49)throw Error("oversized LEB");}}
function scan(start:number,end:number,label:string):void{
 if(bytes.readUInt32LE(start)!==0x6d736100)throw Error(`missing wasm header at ${label}`);
 let at=start+8;const totals=new Map<string,number>();
 while(at<end){const section=at,id=bytes[at++]!;const [size,payload]=leb(at);at=payload+size;if(at>end)throw Error(`section overflow in ${label}`);let key=`section-${id}`;if(id===0){const [length,name]=leb(payload);key=`custom:${bytes.toString("utf8",name,name+length)}`;}totals.set(key,(totals.get(key)??0)+at-section);if(label==="component"&&id===1&&size>=8&&bytes.readUInt32LE(payload)===0x6d736100)scan(payload,at,`${label}/core`);}
 console.log(JSON.stringify({label,bytes:end-start,sections:Object.fromEntries([...totals].sort((a,b)=>b[1]-a[1]))}));
}
scan(0,bytes.length,"component");
