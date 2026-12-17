import assert from "node:assert/strict";
import {readFile,writeFile} from "node:fs/promises";
import {join} from "node:path";
import sharp from "sharp";
import { PNG } from "pngjs";
const root=import.meta.dir;
const fixture=JSON.parse(await readFile(join(root,"apng-two-frame.fixture.json"),"utf8")) as {width:number;height:number;loops:number;delayNumerator:number;delayDenominator:number;frames:number[][]};
const crc=(data:Uint8Array)=>{let n=0xffffffff;for(const byte of data){n^=byte;for(let i=0;i<8;i++)n=(n>>>1)^((n&1)?0xedb88320:0);}return (n^0xffffffff)>>>0;};
const chunk=(kind:string,data:Buffer)=>{const label=Buffer.from(kind),length=Buffer.alloc(4),sum=Buffer.alloc(4);length.writeUInt32BE(data.length);sum.writeUInt32BE(crc(Buffer.concat([label,data])));return Buffer.concat([length,label,data,sum]);};
const u32=(...values:number[])=>{const b=Buffer.alloc(values.length*4);values.forEach((v,i)=>b.writeUInt32BE(v,i*4));return b;};
const pngs=await Promise.all(fixture.frames.map(async rgba=>{const raw=Buffer.alloc(fixture.width*fixture.height*4);for(let i=0;i<raw.length;i+=4)raw.set(rgba,i);return sharp(raw,{raw:{width:fixture.width,height:fixture.height,channels:4}}).png().toBuffer();}));
function chunks(png:Buffer){const out:Array<{kind:string;data:Buffer}>=[];for(let at=8;at<png.length;){const n=png.readUInt32BE(at),kind=png.toString("ascii",at+4,at+8),data=png.subarray(at+8,at+8+n);assert.equal(png.readUInt32BE(at+8+n),crc(png.subarray(at+4,at+8+n)));out.push({kind,data});at+=12+n;}return out;}
const [a,b]=pngs.map(chunks);const ihdr=a.find(v=>v.kind==="IHDR")!.data;assert.deepEqual(ihdr,b.find(v=>v.kind==="IHDR")!.data);
const idat=(rows:ReturnType<typeof chunks>)=>Buffer.concat(rows.filter(v=>v.kind==="IDAT").map(v=>v.data));
const frame=(seq:number)=>{const data=Buffer.alloc(26);data.writeUInt32BE(seq);data.writeUInt32BE(fixture.width,4);data.writeUInt32BE(fixture.height,8);data.writeUInt16BE(fixture.delayNumerator,20);data.writeUInt16BE(fixture.delayDenominator,22);return data;};
const apng=Buffer.concat([pngs[0].subarray(0,8),chunk("IHDR",ihdr),chunk("acTL",u32(2,fixture.loops)),chunk("fcTL",frame(0)),chunk("IDAT",idat(a)),chunk("fcTL",frame(1)),chunk("fdAT",Buffer.concat([u32(2),idat(b)])),chunk("IEND",Buffer.alloc(0))]);
const parsed=chunks(apng);assert.deepEqual(parsed.map(v=>v.kind),["IHDR","acTL","fcTL","IDAT","fcTL","fdAT","IEND"]);assert.equal(parsed.find(v=>v.kind==="acTL")!.data.readUInt32BE(0),2);
for(let i=0;i<pngs.length;i++){const raw=await sharp(pngs[i]).ensureAlpha().raw().toBuffer();for(let at=0;at<raw.length;at+=4)assert.deepEqual([...raw.subarray(at,at+4)],fixture.frames[i]);}
const reconstructed=Buffer.concat([pngs[0].subarray(0,8),chunk("IHDR",ihdr),chunk("IDAT",parsed.find(v=>v.kind==="fdAT")!.data.subarray(4)),chunk("IEND",Buffer.alloc(0))]);
const second=PNG.sync.read(reconstructed);assert.deepEqual([second.width,second.height],[fixture.width,fixture.height]);
for(let i=0;i<second.data.length;i+=4)assert.deepEqual([...second.data.subarray(i,i+4)],fixture.frames[1],"pngjs must independently decode fdAT pixels");
for(const control of parsed.filter(v=>v.kind==="fcTL")){assert.deepEqual([control.data.readUInt16BE(20),control.data.readUInt16BE(22)],[fixture.delayNumerator,fixture.delayDenominator]);}
const metadata=await sharp(apng,{animated:true}).metadata();
const animation=await sharp(apng,{animated:true}).ensureAlpha().raw().toBuffer({resolveWithObject:true});
console.log("[APNG]",JSON.stringify({bytes:apng.length,metadata,rawHeight:animation.info.height,rawPixels:[...animation.data]}));
if(process.argv.includes("--write")){const path=join(root,"🗑️generated","two-frame-reference.apng");await writeFile(path,apng,{flag:"wx"});console.log("[APNG] written",path);}

export {apng};
