import {chromium} from "playwright";
import {join} from "node:path";
import assert from "node:assert/strict";
const browser=await chromium.launch({channel:"chrome"});
const base=process.argv[2]??"http://127.0.0.1:6072/";
const locale=process.argv[3]??"en-US";
const de=locale.startsWith("de");
const page=await browser.newPage({locale,colorScheme:"dark",viewport:de?{width:360,height:740}:{width:1280,height:800}});
const shot=name=>page.screenshot({path:join(import.meta.dirname,"🗑️generated",locale+name+".png")});
const errors=[];
page.on("pageerror",e=>errors.push(e.message));
page.setDefaultTimeout(20000);
async function fits(view){
 await page.waitForTimeout(700);
 const overhang=await page.locator('[data-stage='+view+']').evaluate(stage=>{
  const box=stage.getBoundingClientRect(), art=stage.querySelector('[data-near] svg').getBoundingClientRect();
  return [box.left-art.left,art.right-box.right,box.top-art.top,art.bottom-box.bottom];
 });
 console.log(view,overhang);
 assert.ok(Math.max(...overhang)<2);
}
try{
 if(!process.argv.includes("cards")){
 await page.goto(base+"#/playground");
 const picker=page.locator("aside.staffage-playground-picker");
 const menu=picker.locator("select");
 await menu.selectOption("houses");
 const choices=picker.locator("li button");
 await page.waitForFunction(()=>document.querySelectorAll("aside.staffage-playground-picker li button").length===8);
 if(process.argv.includes("all-sites")){
  for(let i=0;i<8;i++){
   const option=choices.nth(i);
   console.log(await option.innerText());
   await option.click();
   for(const view of ["section","plan"]){
    await page.locator("[data-tab="+view+"]").first().click();
    await page.locator("[data-stage="+view+"] [data-near] svg").first().waitFor();
    await fits(view);
   }
   await page.getByRole("button",{name:"Remove all",exact:true}).click();
  }
  assert.deepEqual(errors,[]);
  await browser.close();
  process.exit(0);
 }
 const title=await choices.first().locator("span").nth(1).textContent();
 console.log("houses",title);
 const search=picker.locator("input[type=search]");
 await search.fill("zzzmissing");
 assert.equal(await choices.count(),0);
 await search.fill(title);
 assert.ok(await choices.count()>0 && await choices.count()<8);
 await choices.first().click();
 await page.locator("[data-stage=section] [data-near] svg").first().waitFor();
 await shot("section");
 await fits("section");
 await page.locator("[data-tab=plan]").first().click();
 await page.locator("[data-stage=plan] [data-plan-turn] svg").first().waitFor();
 await shot("plan");
 await fits("plan");
 const button=page.locator("header").getByRole("button",{name:de?"SVG exportieren":"Export SVG"});
 const download=page.waitForEvent("download");
 await button.click();
 const file=await download;
 const bytes=[];
 for await(const part of await file.createReadStream())bytes.push(part);
 const svg=Buffer.concat(bytes).toString();
 assert.match(svg,/<svg/);
 assert.ok(svg.length>1000);
 console.log("plan export",svg.length);
 await page.locator("[data-tab=model]").first().click();
 await page.locator('[data-model-playground][data-state=ready]:not([data-parts="0"])').waitFor();
 assert.ok(await button.isDisabled());
 await shot("model");
 console.log("model ready");
 }
 if(!process.argv.includes("houses")){
 await page.goto(base+"#/machinery");
 await page.setViewportSize({width:1024,height:609});
 const card=page.locator('[data-card="asset:heat-pump-outdoor-unit"]').first();
 await card.scrollIntoViewIfNeeded();
 for(const width of [800,1024,1280]){
  await page.setViewportSize({width,height:609});
  await page.waitForTimeout(500);
  await card.scrollIntoViewIfNeeded();
  await shot("chip"+width);
  const info=await card.evaluate(el=>{
   const chip=el.querySelector('[data-slot=staffage-card-title-chip]');
   const h=chip.querySelector("h2,h3");
   return [chip.offsetWidth/el.offsetWidth,getComputedStyle(h).textOverflow,h.scrollWidth,h.clientWidth,h.querySelector("[title]").title,el.querySelector('[data-slot=window-chrome-footer-left]').innerText];
  });
  console.log(width,info);
  assert.ok(info[0]<=.71);
  assert.equal(info[1],"ellipsis");
  assert.ok(info[4].includes("12 kW"));
  assert.match(info[5],de?/1,45 m/:/1\.45 m/);
 }
 await page.setViewportSize({width:320,height:640});
 const link=page.locator('[data-staffage-asset-list] a[href*="heat-pump-outdoor-unit"]').first();
 await link.waitFor();
 assert.match(await link.innerText(),de?/1,45 m/:/1\.45 m/);
 await link.click();
 const toggle=page.locator("header").getByRole("button",{name:"Export",exact:true});
 await toggle.waitFor();
 assert.ok((await toggle.boundingBox()).y<640);
 await toggle.click();
 await page.locator("[data-section=export]").waitFor();
 await shot("phone-export");
 await toggle.click();
 await page.locator("[data-section=export]").waitFor({state:"hidden"});
 console.log("phone details passed");
 }
 assert.deepEqual(errors,[]);
} catch(err){await shot("failure").catch(()=>{});console.log(page.url(),errors);throw err}
finally{await browser.close()}
