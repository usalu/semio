import { chromium } from "playwright";
import assert from "node:assert/strict";
const browser=await chromium.launch({channel:"chrome"});
try {
 for(const [width,height] of [[1440,900],[1280,590]]) {
  const page=await browser.newPage({locale:"en-US",viewport:{width,height}});
  const failures=[];
  page.on("pageerror",error=>failures.push(error.message));
  let release;
  const gate=new Promise(resolve=>release=resolve);
  let count=0;
  await page.route("**/*",async route=>{
   if(/staffage-asset|\/🔣️?(?:\.json)?-.*\.js/.test(decodeURIComponent(route.request().url()))){
    const delay=[220,90,30,0][count++%4];
    await gate;
    await new Promise(resolve=>setTimeout(resolve,delay));
   }
   await route.continue().catch(()=>{});
  });
  await page.goto(process.argv[2]??"http://127.0.0.1:6072/");
  await page.waitForSelector('[data-still="humans"] use',{state:"attached"});
  await page.waitForTimeout(400);
  const slots=page.locator('[data-preview-slot]');
  const start=await slots.evaluateAll(nodes=>nodes.map(el=>[el.dataset.previewSlot,el.style.left,el.style.top,el.dataset.scale]));
  console.log(width,start.length,count);
  assert.ok(start.length>=25);
  await page.evaluate(()=>{
   const slots=[...document.querySelectorAll('[data-preview-slot]')];
   window.jumps=[];
   window.first={};
   const sample=()=>{
    slots.forEach((slot,i)=>{
     const placed=slot.querySelector('[data-placed]');
     const drawn=!!placed?.querySelector("svg");
     const still=getComputedStyle(slot.querySelector('[data-still]')).visibility!=="hidden";
     if(!slot.isConnected || (!drawn && !still))window.jumps.push([i,drawn,still]);
     if(drawn && !(i in window.first))window.first[i]=placed.querySelector("desc")?.textContent.match(/, t = ([0-9.]+) s/)?.[1]??"unknown";
    });
   };
   sample();
   new MutationObserver(sample).observe(document.body,{childList:true,subtree:true});
  });
  release();
  await page.waitForFunction(()=>Object.keys(window.first).length>=12,null,{timeout:30000});
  await page.waitForTimeout(450);
  const end=await slots.evaluateAll(nodes=>nodes.map(el=>[el.dataset.previewSlot,el.style.left,el.style.top,el.dataset.scale]));
  const result=await page.evaluate(()=>[window.jumps.slice(0,5),Object.values(window.first)]);
  console.log(width,result);
  assert.deepEqual(end,start);
  assert.deepEqual(result[0],[]);
  assert.ok(result[1].every(time=>Number(time)===0));
  assert.deepEqual(failures,[]);
  await page.close();
 }
} finally {await browser.close()}
