/** 🖼️ Arrange rendered views by denominator for the human review. */
import sharp from "sharp";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
const dir=join(import.meta.dir,"../🗑️generated/aquarell");
for(const slug of process.argv.slice(2)){
  const lines=readdirSync(dir).filter(f=>f.startsWith("review-"+slug+"-")&&f.endsWith(".txt")).sort((a,b)=>a.localeCompare(b,"en",{numeric:true}));
  const tiles=[];
  for(const name of lines){
    const path=readFileSync(join(dir,name),"utf8").trim().split("\n").at(-1);
    if (!path?.endsWith(".png")) throw Error(name);
    tiles.push(await sharp(path).resize(840,270,{fit:"contain",background:"#f7f3e8"}).png().toBuffer());
  }
  await sharp({create:{width:840,height:270*tiles.length,channels:3,background:"#f7f3e8"}})
   .composite(tiles.map((input,i)=>({input,left:0,top:i*270}))).png().toFile(join(dir,"review-"+slug+".png"));
}
