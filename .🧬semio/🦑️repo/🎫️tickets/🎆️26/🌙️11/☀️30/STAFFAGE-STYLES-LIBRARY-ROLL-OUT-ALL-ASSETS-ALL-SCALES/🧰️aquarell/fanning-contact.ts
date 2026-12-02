/** 🖼️ Compare native front projections without changing their aspect ratios. */
import sharp from "sharp"
import {join} from "node:path"
const dir=join(import.meta.dir,"../🗑️generated/aquarell")
const items=[]
const poses=["relaxed","0","0.5","1","1.5"]
for (const [j,tag] of ["before","after"].entries()) for(const [k,view] of ["elevation","front"].entries()) for(const [i,pose] of poses.entries()){
 const tile=await sharp(join(dir,`fanning-${pose}-${tag}-${view}.svg`),{density:720}).resize(80,140,{fit:"contain",background:"#f7f3e8"}).flatten({background:"#f7f3e8"}).png().toBuffer()
 items.push({input:tile,left:i*80,top:(j*2+k)*140})
}
await sharp({create:{width:400,height:560,channels:3,background:"#f7f3e8"}}).composite(items).png({palette:true}).toFile(join(dir,"fanning-comparison.png"))
