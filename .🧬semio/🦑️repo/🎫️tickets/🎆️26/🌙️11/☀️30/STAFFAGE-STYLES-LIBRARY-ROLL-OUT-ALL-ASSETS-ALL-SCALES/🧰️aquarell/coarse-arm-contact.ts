/** 🧶 Compare the original and jointed arms in six alternate-pose elevations. */
import sharp from "sharp"
import {join} from "node:path"
const dir=join(import.meta.dir,"../🗑️generated/aquarell/arm-study")
const cases=["cyclist-standing-on-pedals","cyclist-dismounted-astride","e-scooter-rider-kicking-off","e-scooter-rider-braking","elderly-person-knitting-inspecting-work","elderly-person-knitting-reaching-for-yarn"]
const items=[]
for(const [i,name] of cases.entries())for(const [j,tag] of ["before","after"].entries()){
 const tile=await sharp(join(dir,`${name}-${tag}.svg`),{density:800}).resize(135,160,{fit:"contain",background:"#f7f3e8"}).flatten({background:"#f7f3e8"}).png().toBuffer()
 items.push({input:tile,left:(i%2*2+j)*135,top:Math.floor(i/2)*160})
}
await sharp({create:{width:540,height:480,channels:3,background:"#f7f3e8"}}).composite(items).png({palette:true}).toFile(join(dir,"comparison.png"))
