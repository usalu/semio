import { chromium } from "playwright";
const browser = await chromium.launch({ channel: "chrome", headless: true });
try {
 for (const [label, viewport] of [["desktop",{width:1440,height:900}],["phone",{width:375,height:812}]] as const) {
  const context = await browser.newContext({viewport,locale:"en-GB"});
  const page = await context.newPage();
  page.setDefaultTimeout(12000);
  const errors:string[]=[]; page.on("pageerror",e=>errors.push(e.message));
  const start=performance.now();
  try {
   const response=await page.goto("http://127.0.0.1:6041/?example=demo",{waitUntil:"domcontentloaded",timeout:45000});
   const dom=Math.round(performance.now()-start);
   const register=page.locator('[data-surface-window-kind-id="architect-register"]');
   await register.getByRole("button",{name:"Reception",exact:true}).waitFor({timeout:45000});
   const ready=Math.round(performance.now()-start);
   const layout=await page.evaluate(()=>({documentWidth:document.documentElement.scrollWidth,viewportWidth:innerWidth,bodyWidth:document.body.scrollWidth,navigation:performance.getEntriesByType("navigation").map(x=>x.toJSON()),resources:performance.getEntriesByType("resource").map(x=>x.toJSON()).sort((a,b)=>b.transferSize-a.transferSize).slice(0,12).map(x=>({name:x.name,transferSize:x.transferSize,encodedBodySize:x.encodedBodySize,duration:Math.round(x.duration)}))}));
   const button=register.getByRole("button",{name:"Reception",exact:true});
   const rect=await button.boundingBox(); let edit="unavailable";
   try {await button.scrollIntoViewIfNeeded();await button.press("F2",{timeout:5000});const field=register.getByRole("textbox",{name:"Rename: Reception",exact:true});await field.waitFor({timeout:5000});edit="rename input reachable";await field.press("Escape");} catch(e){edit=String(e).slice(0,350)}
   console.log(JSON.stringify({label,status:response?.status(),domMs:dom,readyMs:ready,rect,edit,...layout,errors}));
  }catch(e){console.log(JSON.stringify({label,elapsed:Math.round(performance.now()-start),failure:String(e).slice(0,1500),errors,body:(await page.locator("body").innerText().catch(()=>"")).slice(0,2000)}));}
  await context.close();
 }
} finally {await browser.close()}
