import {chromium} from "playwright";
const natural=process.argv.includes("--natural");
const browser=await chromium.launch({channel:"chrome"});
try{
 const page=await browser.newPage({locale:"en-US",viewport:{width:1440,height:900}});
 await page.goto("http://127.0.0.1:6072/");
 await page.locator("[data-frieze] svg").first().waitFor({state:"attached"});
 const cdp=await page.context().newCDPSession(page);
 for(let i=0;i<8;i++){
   await page.waitForTimeout(natural?5000:2500);
   const count=await page.evaluate(()=>{let n=1;const w=document.createTreeWalker(document,NodeFilter.SHOW_ALL);while(w.nextNode())n++;return n});
   const before=await cdp.send("Memory.getDOMCounters");
   if(!natural) await cdp.send("HeapProfiler.collectGarbage");
   console.log(count,before.nodes,(await cdp.send("Memory.getDOMCounters")).nodes);
 }
}finally{await browser.close()}
