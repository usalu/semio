/** 🖼️ Arrange the native light and dark figure proofs with identical magnification. */
import sharp from "sharp";
import { readFileSync } from "node:fs";
import { resolve,join } from "node:path";
const dir=resolve(import.meta.dirname,"..","🗑️generated","futuristic","figure-audit");
const slug=process.argv[2]??"barista";
const items:any[]=[];
for(const [r,variant] of ["registry","matching","fine"].entries())for(const [t,theme] of ["light","dark"].entries())for(const [c,pov] of ["front","plan","elevation","axonometric"].entries()){
 const svg=readFileSync(join(dir,[slug,variant,theme,pov].join("-")+".svg"));
 const img=await sharp(svg,{density:1080}).resize(135,135,{fit:"contain",background:theme==="dark"?"#050a1e":"#f1f5fc"}).png().toBuffer();
 items.push({input:img,left:(t*4+c)*135,top:r*138});
}
await sharp({create:{width:1080,height:414,channels:3,background:"white"}}).composite(items).jpeg().toFile(join(dir,slug+".jpg"));