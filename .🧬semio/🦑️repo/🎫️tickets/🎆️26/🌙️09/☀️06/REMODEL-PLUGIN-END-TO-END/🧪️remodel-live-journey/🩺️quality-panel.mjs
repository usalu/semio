import { createRequire } from "node:module";
import { readFileSync, writeFileSync } from "node:fs";
const { chromium }=createRequire(process.env.HOME+"/.rb/pg/package.json")("@playwright/test");
const browser=await chromium.launch({channel:"chrome",args:["--use-angle=metal","--enable-unsafe-swiftshader"]});
const context=await browser.newContext({viewport:{width:1440,height:900},locale:"en-US"});
const page=await context.newPage();
try{
 await page.goto(process.argv[2]??"http://127.0.0.1:60443/?example=demo",{timeout:120000});
 await page.locator('[id="remodeling.media"]').first().waitFor({timeout:120000});
 await page.waitForTimeout(2000);
 const snapshot=()=>page.evaluate(()=>({
  matches:[...document.querySelectorAll('[id*="remodeling.qc"]')].map(e=>({id:e.id,html:e.outerHTML.slice(0,1000),rect:e.getBoundingClientRect().toJSON(),display:getComputedStyle(e).display,visibility:getComputedStyle(e).visibility})),
  tabs:[...document.querySelectorAll('[data-slot="panel-tab-button"]')].map(e=>({id:e.id,name:e.textContent?.trim(),rect:e.getBoundingClientRect().toJSON()}))
 }));
 const initial=await snapshot(),steps=[];
 for(const id of ["remodeling.media","remodeling.run","remodeling.results","remodeling.parameters","remodeling.mesh","remodeling.align","remodeling.export","remodeling.qc","remodeling.calibration","remodeling.tracks"]){
  const tab=page.locator('[id="'+id+'"]').first();
  const count=await tab.count(),visible=count>0&&await tab.isVisible();
  steps.push({id,count,visible});
  if(visible && await tab.getAttribute("aria-selected")!=="true" && await tab.getAttribute("aria-pressed")!=="true")await tab.click();
  await page.waitForTimeout(800);
 }
 const final=await snapshot();
 const settings=page.locator('[id="framework.settings"]').first();
 await settings.click(); await page.waitForTimeout(800);
 const quality=page.locator('[id="remodeling.qc"]').first();
 const revealed={count:await quality.count(),visible:await quality.isVisible().catch(()=>false)};
 if(revealed.visible){if(await quality.getAttribute("aria-selected")!=="true"&&await quality.getAttribute("aria-pressed")!=="true")await quality.click();await page.waitForTimeout(800);await page.evaluate(readFileSync(createRequire(process.cwd()+"/package.json").resolve("axe-core/axe.min.js"),"utf8"));revealed.violations=await page.evaluate(async()=> (await window.axe.run(document,{runOnly:{type:"rule",values:["button-name","input-button-name","label","select-name","link-name","aria-command-name","aria-input-field-name","aria-toggle-field-name","aria-tooltip-name","aria-dialog-name","aria-treeitem-name"]},resultTypes:["violations"]})).violations.flatMap(v=>v.nodes.map(n=>v.id+" "+n.target.join(" "))));}

 writeFileSync(new URL("../🗑️generated/quality-panel.json",import.meta.url),JSON.stringify({initial,steps,final,revealed},null,2));
 console.log(JSON.stringify({initialMatches:initial.matches,steps,finalMatches:final.matches,tabIds:final.tabs.map(e=>e.id),revealed}));
}finally{await context.close();await browser.close();}
