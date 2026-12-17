import { chromium } from "playwright";
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
const {entries,categories}=JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔣️.json"));
const batches=JSON.parse(readFileSync(new URL("./🗂️batches.json",import.meta.url)));
const rows=Object.values(batches).flat().flatMap(({slug,missing})=>missing.map(scale=>[slug,scale]));
for(const c of categories) if(!rows.some(([slug])=>entries.some(e=>e.id===slug && e.category===c.id)))rows.push([entries.find(e=>e.category===c.id).id,"500"]);
const errors=[];
const browser=await chromium.launch({channel:"chrome"});
try{
 let page;
 for(const [i,[slug,scale]] of rows.entries()){
   if(i%8===0){
     await page?.close();
     page=await browser.newPage({locale:"en-US",reducedMotion:"reduce"});
     page.on("pageerror",e=>errors.push(e.message));
     page.on("response",r=>{if(r.status()>=400)errors.push([r.status(),r.url()])});
   }
   const e=entries.find(x=>x.id===slug);
   const style=e.styles[i%e.styles.length];
   const route="http://127.0.0.1:6072/#/"+e.category+"/"+slug+"?st="+style+"&scale="+scale;
   console.log(i,slug,scale,style);
   await page.goto(route,{waitUntil:"domcontentloaded"});
   await page.locator('[data-staffage-figure][data-asset="'+slug+'"] svg').first().waitFor({state:"visible",timeout:18000});
   await page.waitForFunction(scale=>document.body.innerText.includes("1:"+scale+" ·")&&!/Loading the .* rendition/i.test(document.body.innerText),scale,{timeout:10000});
   assert.doesNotMatch(await page.locator("body").innerText(),/failed to load|not available at 1:|could not be loaded/i);
   assert.deepEqual(errors,[]);
 }
 console.log(rows.length,"passed");
}finally{await browser.close()}
