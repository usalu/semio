/** 🖨️ Rasterise each figure at the physical 1:500 size and 600 dpi. */
import sharp from "sharp";
import { readFileSync } from "node:fs";
import { resolve,join } from "node:path";
const dir=resolve(import.meta.dirname,"..","🗑️generated","futuristic","figure-audit");
const names=["standing-adult","barista","basketball-player","child-on-kick-scooter","construction-worker-with-shovel","courier-with-hand-truck"];
const parts=[];
for(const [row,slug] of names.entries()){
 for(const [col,theme] of ["light","dark"].entries()){
  const svg=readFileSync(join(dir,[slug,"fine",theme,"front"].join("-")+".svg"));
  const extent=svg.toString().match(/width="([\d.]+)mm" height="([\d.]+)mm"/)!;
  const w=Math.round(Number(extent[1])*600/25.4),h=Math.round(Number(extent[2])*600/25.4);
  const sized=Buffer.from(svg.toString().replace(extent[0],`width="${w}" height="${h}"`));
  const {data,info}=await sharp(sized,{density:72}).png().toBuffer({resolveWithObject:true});
  console.log(slug,theme,svg.toString().match(/height="([\d.]+)mm"/)?.[1],info.width,info.height);
  parts.push({input:data,left:col*135+4,top:row*112+4});
 }
}
await sharp({create:{width:270,height:672,channels:3,background:"white"}}).composite(parts).png().toFile(join(dir,"actual-paper.png"));