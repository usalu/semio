import sharp from "sharp";
import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";
import { probePicture } from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️picture-original/🟦️.ts";

const input = await sharp({create:{width:24,height:16,channels:4,background:{r:34,g:128,b:207,alpha:0.7}}}).withMetadata({orientation:6}).webp({lossless:true}).toBuffer();
let at=12, frame;
while(at+8<=input.length){const size=input.readUInt32LE(at+4),tag=input.toString("ascii",at,at+4);if(tag==="VP8L"){frame={at,size};break;}at+=8+size+(size&1);}
assert(frame && frame.size>6);
const length=5, start=frame.at+8, tail=start+frame.size+(frame.size&1);
const head=Buffer.from(input.subarray(0,start));head.writeUInt32LE(length,frame.at+4);
const broken=Buffer.concat([head,input.subarray(start,start+length),Buffer.alloc(length&1),input.subarray(tail)]);broken.writeUInt32LE(broken.length-8,4);
assert.deepEqual(probePicture(broken),probePicture(input));
await sharp(input).raw().toBuffer();
await assert.rejects(sharp(broken).raw().toBuffer());
await writeFile(new URL("./webp-entropy-valid.webp",import.meta.url),input);
await writeFile(new URL("./webp-entropy-truncated.webp",import.meta.url),broken);
console.log(JSON.stringify({valid:input.length,truncated:broken.length,frame:frame.size,header:probePicture(input)}));
