import { createRequire } from "node:module";
import { writeFileSync } from "node:fs";
const { chromium } = createRequire(process.env.HOME + "/.rb/pg/package.json")("@playwright/test");
const browser = await chromium.launch({channel:"chrome",args:["--use-angle=metal","--enable-unsafe-swiftshader"]});
const context = await browser.newContext({viewport:{width:1440,height:900},locale:"en-US"});
const page = await context.newPage();
const visited = [];
const focus = async () => page.evaluate(() => {
  const e = document.activeElement;
  const parent = e?.closest('[role="tree"],[role="tablist"],[role="toolbar"],[role="menubar"],[role="menu"]');
  return {tag:e?.tagName,id:e?.id,role:e?.getAttribute("role"),name:e?.getAttribute("aria-label")||e?.textContent?.trim().slice(0,60),tabindex:e?.getAttribute("tabindex"),selected:e?.getAttribute("aria-selected"),pressed:e?.getAttribute("aria-pressed"),expanded:e?.getAttribute("aria-expanded"),owner:parent?.getAttribute("role"),ownerId:parent?.id};
});
const here = async ending => page.evaluate(ending => {
  for(let n=document.activeElement;n&&n!==document.body;n=n.parentElement) if(n.id===ending||n.id.endsWith('/'+ending)||n.id.endsWith('.'+ending))return true;
  return false;
},ending);
const reach = async ending => {
 const explored=new Set();
 for(let stop=0;stop<200;stop++){
  await page.keyboard.press("Tab");
  let f=await focus();visited.push({key:"Tab",...f});
  if(await here(ending))return true;
  const g=await page.evaluate(()=>{const o=document.activeElement?.closest('[role="tree"],[role="tablist"],[role="toolbar"],[role="menubar"]');return o?(o.id||o.getAttribute("role")+':'+[...document.querySelectorAll('[role="'+o.getAttribute("role")+'"]')].indexOf(o)):null});
  if(!g||explored.has(g))continue;
  explored.add(g);
  for(const key of ["ArrowDown","ArrowRight"])for(let i=0;i<30;i++){
   await page.keyboard.press(key);
   if(i===0||i===29)visited.push({key,...await focus()});
   if(await here(ending)){visited.push({key,found:true,...await focus()});return true}
  }
 }
 return false;
};
try {
 await page.goto("http://127.0.0.1:60443/?example=demo",{timeout:120000});
 await page.locator('[id="remodeling.media"]').first().waitFor({timeout:120000});
 await page.waitForTimeout(2000);
 const media=await reach("remodeling.media");const before=await focus(); const beforeTarget=await page.locator('[id$="remodeling-media.import-photos"]').evaluateAll(es=>es.map(e=>({id:e.id,visible:!!(e.offsetWidth||e.offsetHeight||e.getClientRects().length)})));
 await page.keyboard.press("Enter");await page.waitForTimeout(1500);
 const after=await focus();
 const target=await page.locator('[id$="remodeling-media.import-photos"]').evaluateAll(es=>es.map(e=>({html:e.outerHTML.slice(0,1000),visible:!!(e.offsetWidth||e.offsetHeight||e.getClientRects().length)})));
 const photo=await reach("remodeling-media.import-photos");
 writeFileSync(new URL("../🗑️generated/keyboard-focus.json", import.meta.url), JSON.stringify({media,before,beforeTarget,after,target,photo,visited},null,2));
 console.log(JSON.stringify({media,before,beforeTarget,after,target,photo,visits:visited.length}));
}finally{await context.close();await browser.close();}
