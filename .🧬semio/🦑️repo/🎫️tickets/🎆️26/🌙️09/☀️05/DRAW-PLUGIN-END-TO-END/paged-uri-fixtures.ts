import {largeRaster} from "./large-raster-browser.mjs";
import sharp from "sharp";
import {join} from "node:path";
const out=join(import.meta.dir,"🗑️generated","jpeg-paged");
const browser=await largeRaster("png");
let seed=3862353319;const pixels=Buffer.alloc(1600*1600*4);
for(let i=0;i<pixels.length;i++){seed^=seed<<13;seed^=seed>>>17;seed^=seed<<5;pixels[i]=seed>>>24}
const large=await sharp(pixels,{raw:{width:1600,height:1600,channels:4}}).png().toBuffer();
for(const [name,bytes,w,h] of [["png-960",browser.buffer,960,960],["png-1600",large,1600,1600]] as const){
 const meta=await sharp(bytes).metadata();if(meta.width!==w||meta.height!==h)throw Error("Sharp rejected "+name);
 await Bun.write(join(out,name+".png"),bytes);await Bun.write(join(out,name+".uri"),"data:image/png;base64,"+bytes.toString("base64"));
 console.log(name,bytes.length,"URI",22+Math.ceil(bytes.length/3)*4);
}
