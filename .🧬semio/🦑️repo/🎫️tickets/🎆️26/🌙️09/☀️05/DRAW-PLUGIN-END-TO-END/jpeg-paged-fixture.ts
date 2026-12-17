import sharp from "sharp";
import {join} from "node:path";
const out=join(import.meta.dir,"🗑️generated","jpeg-paged");
const rgb=Buffer.alloc(16*16*3,128);
const encoded=await sharp(rgb,{raw:{width:16,height:16,channels:3}}).jpeg({quality:90,chromaSubsampling:"4:4:4"}).toBuffer();
if(encoded[0]!==255||encoded[1]!==216)throw Error("unexpected Sharp JPEG");
const marker=Buffer.alloc(4088);marker.set([255,225,15,246]);const jfif=Buffer.from([255,224,0,16,74,70,73,70,0,1,1,0,0,1,0,1,0,0]);const bytes=Buffer.concat([encoded.subarray(0,2),marker,jfif,encoded.subarray(2)]);
if(bytes.subarray(4094,4099).toString("binary")!=="JFIF\0")throw Error("marker alignment");
await Bun.write(join(out,"cross-page.jpg"),bytes);
await Bun.write(join(out,"sharp.rgba"),await sharp(bytes).ensureAlpha().raw().toBuffer());
console.log("Sharp JPEG and oracle generated",bytes.length);

const big=Buffer.alloc(65537);big.set([255,225,255,255]);const large=Buffer.concat([encoded.subarray(0,2),...Array(112).fill(big),encoded.subarray(2)]);await Bun.write(join(out,"large-app.jpg"),large);await Bun.write(join(out,"large-app.rgba"),await sharp(large).ensureAlpha().raw().toBuffer());
