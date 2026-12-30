/** 🧪️ Generate five neutral PNG filter rows and validate with libvips. */
import sharp from "sharp";
import { deflateSync } from "node:zlib";
import { writeFile } from "node:fs/promises";
import { resolve } from "node:path";
const root=resolve(import.meta.dir,"../../../../../../..");
const target=resolve(root,"🧰️framework/🔨️modules/🔲️pixels/📷️png/📥️decode/🏃️batch/🧪️tests/png-filters.json");
const previous=Buffer.from([1,19,37,255,59,73,91,255,109,127,149,255,167,181,199,255]);
const decoded=Buffer.from([211,3,17,255,31,47,61,255,79,97,113,255,131,151,173,255]);
function paeth(a:number,b:number,c:number){const p=a+b-c,da=Math.abs(p-a),db=Math.abs(p-b),dc=Math.abs(p-c);return da<=db&&da<=dc?a:db<=dc?b:c;}
function filtered(row:Buffer,prev:Buffer|null,kind:number){return Buffer.from(row.map((v,i)=>{const a=i>=4?row[i-4]:0,b=prev?.[i]??0,c=i>=4?(prev?.[i-4]??0):0;const predictor=[0,a,b,Math.floor((a+b)/2),paeth(a,b,c)][kind];return (v-predictor+256)&255;}));}
function crc(bytes:Uint8Array){let value=0xffffffff;for(const byte of bytes){value^=byte;for(let i=0;i<8;i++)value=value&1?(value>>>1)^0xedb88320:value>>>1;}return (value^0xffffffff)>>>0;}
function chunk(type:string,data:Buffer){const name=Buffer.from(type),len=Buffer.alloc(4),sum=Buffer.alloc(4);len.writeUInt32BE(data.length);sum.writeUInt32BE(crc(Buffer.concat([name,data])));return Buffer.concat([len,name,data,sum]);}
const ihdr=Buffer.alloc(13);ihdr.writeUInt32BE(4,0);ihdr.writeUInt32BE(2,4);ihdr[8]=8;ihdr[9]=6;const rows=[];for(let filter=0;filter<5;filter++){for(const hasPrevious of [false,true]){const raw=filtered(decoded,hasPrevious?previous:null,filter);const first=hasPrevious?previous:decoded;const second=hasPrevious?decoded:previous;const packed=hasPrevious?Buffer.concat([Buffer.from([0]),first,Buffer.from([filter]),raw]):Buffer.concat([Buffer.from([filter]),raw,Buffer.from([0]),second]);const png=Buffer.concat([Buffer.from([137,80,78,71,13,10,26,10]),chunk("IHDR",ihdr),chunk("IDAT",deflateSync(packed)),chunk("IEND",Buffer.alloc(0))]);const rendered=await sharp(png).raw().toBuffer();if(!rendered.equals(Buffer.concat([first,second])))throw new Error(`libvips mismatch ${filter} ${hasPrevious}`);rows.push({filter,previous:hasPrevious?[...previous]:null,encoded:[...raw],decoded:[...decoded],png:png.toString("base64"),data:[...png],rgba:[...rendered]});}}
await writeFile(target,JSON.stringify({rows},null,2)+"\n");console.log(`libvips verified ${rows.length} PNG filter rows`);
