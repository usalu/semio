import { writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
class Bits {
 constructor(){this.bits=[]}
 bitsOf(value,n){for(let i=n-1;i>=0;i--)this.bits.push((value >>> i)&1)}
 byte(value){this.bitsOf(value,8)}
 short(value){this.byte(value&255);this.byte((value>>>8)&255)}
 long(value){for(let i=0;i<4;i++)this.byte((value>>>(8*i))&255)}
 bs(value){if(value===0)this.bitsOf(2,2);else if(value===256)this.bitsOf(3,2);else if(value<=255){this.bitsOf(1,2);this.byte(value)}else{this.bitsOf(0,2);this.short(value)}}
 bl(value){if(value===0)this.bitsOf(2,2);else if(value<=255){this.bitsOf(1,2);this.byte(value)}else{this.bitsOf(0,2);this.long(value)}}
 handle(code,value){this.byte((code<<4)|1);this.byte(value)}
 bytes(){if(this.bits.length%8)throw Error("unaligned");let out=[];for(let i=0;i<this.bits.length;i+=8)out.push(this.bits.slice(i,i+8).reduce((a,b)=>a*2+b,0));return out}
}
function crc(bytes){let c=0xc0c1;for(let b of bytes){c^=b;for(let i=0;i<8;i++)c=(c>>>1)^((c&1)?0xa001:0)}return c}
function record(weighted, truncated, short=false){
 const b=new Bits();
 b.bitsOf(0,2); b.byte(36); b.handle(0,33); b.bs(0);
 b.bitsOf(0,1); b.bitsOf(2,2); b.bl(0); b.bitsOf(1,1); b.bs(256); b.bitsOf(1,2);
 b.bitsOf(0,2); b.bitsOf(0,2); b.bitsOf(0,2); b.byte(0); b.bitsOf(0,3); b.bs(0); b.byte(29);
 b.bl(1); b.bl(3); b.bitsOf(0,3); b.bitsOf(2,2); b.bitsOf(2,2); b.bl(2); b.bl(truncated && !short?1000:1); b.bitsOf(Number(weighted),1);
 const position=b.bits.length;
 if(!truncated || short){b.bitsOf(2,2);b.bitsOf(1,2);b.bitsOf(2,2);b.bitsOf(1,2);b.bitsOf(2,2);if(weighted)b.bitsOf(1,2);if(short)b.bits.pop()}
 const mainEnd=b.bits.length; b.bitsOf(0,1);
 const h=new Bits(); h.handle(5,16);while((b.bits.length+h.bits.length)%8)h.bitsOf(1,1);
 const payload=new Bits();payload.bits.push(...b.bits,...h.bits);const bytes=payload.bytes();
 const framed=[bytes.length&255,bytes.length>>>8,h.bits.length,...bytes];const checksum=crc(framed);framed.push(checksum&255,checksum>>>8);
 return {weighted,truncated,short,handle:33,mainEnd,position,bytes:framed};
}
const cases=[record(false,false),record(true,false),record(false,true),record(true,true),record(false,true,true),record(true,true,true)];
await writeFile(fileURLToPath(new URL("./dwg-spline-record-cases.json",import.meta.url)),JSON.stringify({cases},null,2)+"\n");
