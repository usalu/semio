/** 🌳 Render the approval apple tree at each print scale from both sides of the crown. */
import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { resolve,join } from "node:path";
import sharp from "sharp";
const root=resolve("🎓️teaching/🏛️architecture/🧍️staffage");
const library=(p:string)=>import(join(root,"🔨️modules",p,"🟦️.ts"));
const { evaluate }=await library("🧮️evaluation");
const { depict,textlessDepictionOptions,loadAxonometric }=await library("🎨️depiction");
const { writeSvg }=await library("📤️export/🖼️svg");
await loadAxonometric();
const catalog=join(root,"🗂️catalog");
const assetPath=join(catalog,"🌳️vegetation/apple-tree");
const read=(p:string)=>JSON.parse(readFileSync(p,"utf8"));
const asset=read(join(assetPath,"🔣️.json")).asset;
const style=read(join(catalog,"🎭️styles/manga/🔣️.json")).style;
const rendition=read(process.argv[3] ?? join(assetPath,"🎭️styles/manga/🔣️.json")).rendition;
const dest=process.argv[2];mkdirSync(dest,{recursive:true});
for (const [label,query] of [["default",{kind:"pose",pose:"summer-fruit-set"}],["breeze",{kind:"clip",clip:"breeze-sway",timeS:1.75}]] as const) {
 const images=[]; const size=280;
 for(const [row,denominator] of [50,100,200,500].entries()){
  const state=evaluate(asset,query,{kind:"scale",scale:{denominator}},{style,rendition});
  for (const [column,[view,az,el]] of [["elevation",0,0],["plan",0,0],["axonometric",-35,20],["axonometric",145,25]].entries()){
   const scene=depict(state,{...textlessDepictionOptions("manga","light-solid",denominator,view),marginMm:1,...(view==="axonometric"?{axonometric:{kind:"free",azimuthDeg:az,elevationDeg:el}}:{})},{});
   const svg=writeSvg(scene);const input=await sharp(Buffer.from(svg),{unlimited:true,density:Math.min(240,Math.max(28,Math.round(25.4*size*1.6/Math.max(scene.widthMm,scene.heightMm))))}).resize(size,size,{fit:"contain",background:"white"}).flatten({background:"white"}).png().toBuffer();
   images.push({input,top:row*size,left:column*size});
  }
 }
 await sharp({create:{width:size*4,height:size*4,channels:3,background:"white"}}).composite(images).png().toFile(join(dest,label+".png"));
}
