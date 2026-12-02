/** 🖼️ Compare native front projections without changing their aspect ratios. */
import sharp from "sharp"
import {join} from "node:path"
const dir=join(import.meta.dir,"../🗑️generated/aquarell")
const scales=[50,100,200,500],tags=["before","after","parked","drive"]
const items=[]
for (const [j,tag] of tags.entries()) for(const [i,n] of scales.entries()){
 const tile=await sharp(join(dir,`hatch-${tag}-${n}.svg`),{density:240}).resize(184,140,{fit:"contain",background:"#f7f3e8"}).flatten({background:"#f7f3e8"}).png().toBuffer()
 items.push({input:tile,left:i*184,top:j*140})
}
await sharp({create:{width:736,height:560,channels:3,background:"#f7f3e8"}}).composite(items).png({palette:true}).toFile(join(dir,"hatch-comparison.png"))
