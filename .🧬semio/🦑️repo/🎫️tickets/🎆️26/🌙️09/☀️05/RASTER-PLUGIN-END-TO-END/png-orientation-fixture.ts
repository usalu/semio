/** 🧭️ Build a neutral PNG orientation fixture and independently render it with libvips. */
import sharp from "sharp";
import { writeFile } from "node:fs/promises";
import { resolve } from "node:path";
const root=resolve(import.meta.dir,"../../../../../../..");
const target=resolve(root,"✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/🪜️base64/🎨️colour/🧪️tests/png-orientation.json");
const pixels=Buffer.from([255,0,0,255,0,255,0,255,0,0,255,255,255,255,0,255,0,255,255,255,255,0,255,255]);
const png=await sharp(pixels,{raw:{width:3,height:2,channels:4}}).png().toBuffer();
function crc(bytes:Uint8Array){let value=0xffffffff;for(const byte of bytes){value^=byte;for(let i=0;i<8;i++)value=value&1?(value>>>1)^0xedb88320:value>>>1;}return (value^0xffffffff)>>>0;}
function exif(orientation:number){return Buffer.from([73,73,42,0,8,0,0,0,1,0,18,1,3,0,1,0,0,0,orientation,0,0,0,0,0,0,0]);}
function chunk(payload:Buffer){const type=Buffer.from("eXIf"),length=Buffer.alloc(4),check=Buffer.alloc(4);length.writeUInt32BE(payload.length);check.writeUInt32BE(crc(Buffer.concat([type,payload])));return Buffer.concat([length,type,payload,check]);}
const cases=[];for(const orientation of [0,1,2,3,4,5,6,7,8]){const data=Buffer.concat([png.subarray(0,33),chunk(exif(orientation)),png.subarray(33)]);const decoded=await sharp(data).autoOrient().raw().toBuffer({resolveWithObject:true});cases.push({orientation,file:data.toString("base64"),width:decoded.info.width,height:decoded.info.height,rgba:[...decoded.data]});}
const plain=await sharp(png).autoOrient().raw().toBuffer({resolveWithObject:true});cases.push({orientation:null,file:png.toString("base64"),width:plain.info.width,height:plain.info.height,rgba:[...plain.data]});
await writeFile(target,JSON.stringify({cases},null,2)+"\n");console.log(`libvips produced ${cases.length} neutral rows`);
