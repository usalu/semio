/** 🖼️ Arrange the native alternate pose proofs for inspection. */
import sharp from "sharp";
import { readFileSync,readdirSync } from "node:fs";
import {join,resolve} from "node:path";
const dir=resolve(import.meta.dirname,"..","🗑️generated","futuristic",process.argv[2]??"pose-repair"),items=[];
const files=readdirSync(dir).filter(x=>x.endsWith(".txt")).sort();
for(const [i,f] of files.entries()){
 const path=readFileSync(join(dir,f),"utf8").match(/written (.+\.png)/)![1];
 items.push({input:await sharp(path).resize(440,205,{fit:"contain",background:"white"}).png().toBuffer(),left:i%3*440,top:Math.floor(i/3)*205});
}
await sharp({create:{width:1320,height:205*Math.ceil(files.length/3),channels:3,background:"white"}}).composite(items).jpeg().toFile(join(dir,"overview.jpg"));