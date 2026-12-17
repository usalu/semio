import {chromium} from "playwright";
const browser=await chromium.launch({channel:'chrome'});
try{
 const page=await browser.newPage({viewport:{width:800,height:609}});
 await page.goto(process.argv[2]??'http://127.0.0.1:6073/');
 await page.waitForSelector('[data-preview-slot] [data-placed] svg',{state:"attached"});
 await page.waitForTimeout(1400);
 console.log(await page.evaluate(()=>{
 const e=document.querySelector('[data-card="category:humans"]');
 const info=n=>{const s=getComputedStyle(n),r=n.getBoundingClientRect();return [n.dataset.slot||n.tagName,Math.round(r.y),Math.round(r.height),s.padding,s.margin,s.display,s.alignItems,s.position,n.className].join(" ")};
 const els=[...e.querySelectorAll("*")].filter(n=>!n.closest("[data-preview-slot],svg") && !n.hasAttribute("aria-hidden")).map(info);
 return [info(e),...els].join("\n");
 }));
 for(const id of ["walking-commuter","labrador-dog","city-car"]){
 const html=await page.locator('[data-placed="'+id+'"] svg').first().evaluate(s=>s.outerHTML.slice(0,800));
 console.log(id,html);
 }
}finally{await browser.close()}
