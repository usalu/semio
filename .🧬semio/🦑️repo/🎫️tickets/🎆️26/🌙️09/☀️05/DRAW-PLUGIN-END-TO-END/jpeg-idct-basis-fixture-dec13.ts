/** 🎨 Create a deterministic mixed-frequency JPEG and independent raw pixels. */
import {createRequire} from "node:module";import {resolve,join} from "node:path";
const require=createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));const sharp=require("sharp"),w=256,h=192,data=Buffer.alloc(w*h*3);
for(let y=0;y<h;y++)for(let x=0;x<w;x++){let i=(y*w+x)*3;data[i]=(3*x+y*5+(x*y)%37)%256;data[i+1]=(x*7+y*2+(x^y))%256;data[i+2]=(x*2+y*11+(x*y)%71)%256}
const image=await sharp(data,{raw:{width:w,height:h,channels:3}}).jpeg({quality:90,chromaSubsampling:"4:4:4"}).toBuffer();const out=join(import.meta.dir,"🗑️generated/jpeg-idct-basis");await Bun.write(join(out,"mixed.jpg"),image);await Bun.write(join(out,"mixed.rgba"),await sharp(image).ensureAlpha().raw().toBuffer());console.log(JSON.stringify({width:w,height:h,bytes:image.length,sharp:sharp.versions.sharp}));
