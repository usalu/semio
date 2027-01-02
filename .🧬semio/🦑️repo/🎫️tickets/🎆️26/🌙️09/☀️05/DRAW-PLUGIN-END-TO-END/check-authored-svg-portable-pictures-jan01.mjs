import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
const require=createRequire(resolve(process.argv[2],"🧭️journeys.mjs"));
const {chromium,webkit}=require("playwright");
const rows=JSON.parse(await readFile(new URL("./🗑️generated/svg-portable-pictures.json",import.meta.url),"utf8"));
assert.equal(rows.length,4);
for(const engine of [chromium,webkit]){
 const browser=await engine.launch(engine===chromium?{executablePath:"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"}:{});
 try{
  const page=await browser.newPage();
  const comparisons=await page.evaluate(async rows=>{
   const outcomes=[];
   for(const {name,svg,reference,width,height} of rows){
    async function draw(mime,content){
     const image=new Image();
     image.src="data:"+mime+";base64,"+content;
     await image.decode();
     const canvas=new OffscreenCanvas(width,height);
     const context=canvas.getContext("2d");
     context.drawImage(image,0,0);
     return context.getImageData(0,0,width,height).data;
    }
    const actual=await draw("image/svg+xml",svg),expected=await draw("image/png",reference);
    outcomes.push({name,changed:actual.reduce((total,value,index)=>total+Number(value!==expected[index]),0),bytes:expected.length});
   }
   return outcomes;
  },rows);
  for(const result of comparisons){
   console.log(engine.name(),result.name,result.changed,result.bytes);
   assert.equal(result.changed,0);
  }
 }finally{await browser.close();}
}
