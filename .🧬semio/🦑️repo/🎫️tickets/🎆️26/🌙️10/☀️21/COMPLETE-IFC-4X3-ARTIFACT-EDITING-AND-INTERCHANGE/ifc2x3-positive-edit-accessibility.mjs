/** ♿ Checks exact IFC2x3 positive-length edit controls on desktop and mobile with axe. */
import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

const [directory,pin]=process.argv.slice(-2);
assert.equal((await inspectStandaloneIfcPages(directory)).sha256,pin);
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🏥️wellness-center-sama-street-level/🏥️wellness-center-sama-street-level.ifc");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
const {origin,server}=await serveStaticSite(directory),browser=await chromium.launch();
const reports=[];
try{
  for(const [width,locale] of [[390,"de"],[1280,"en"],[390,"en"],[1280,"de"]]){
    const page=await browser.newPage({viewport:{width,height:900},locale,hasTouch:width===390});
    try{
      await page.goto(origin);
      await page.addScriptTag({path:createRequire(import.meta.url).resolve("axe-core")});
      await page.locator("#language").selectOption(locale);
      await page.locator("#editor").waitFor({state:"visible"});
      await page.locator("#file").setInputFiles(fixture);
      await page.locator("#entity").selectOption("246");
      await page.locator("#inspect-properties").click();
      const option=page.locator('#property-selector option[value="o:344:318:317"]',{hasText:"Roughness"});
      await option.waitFor({state:"attached"});
      await page.locator("#property-selector").selectOption(await option.getAttribute("value"));
      const input=page.locator("#property-number"),apply=page.locator("#property-apply");
      const audit=()=>page.evaluate(async()=> (await axe.run()).violations.map(({id,nodes})=>[id,nodes.map(n=>n.target)]));
      assert.equal(await input.inputValue(),"914.4");
      assert.equal(await input.evaluate(el=>el.readOnly),true);
      assert.equal(await apply.isDisabled(),true);
      assert.deepEqual(await audit(),[]);
      await page.locator("#earlier-property-check").click();
      await page.waitForFunction(()=>!document.querySelector("#property-apply").disabled);
      assert.equal(await input.evaluate(el=>el.readOnly),false);
      const label=await input.evaluate(el=>el.labels?.[0]?.textContent?.trim());
      const text=await page.locator("#property-type").textContent();
      assert.ok(label);
      assert.match(text,locale==="de"?/Projekteinheit: mm/u:/Project unit: mm/u);
      assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),width);
      assert.deepEqual(await audit(),[]);
      reports.push({width,locale,label,text});
    }finally{await page.close();}
  }
  assert.equal((await inspectStandaloneIfcPages(directory)).sha256,pin);
  console.log(JSON.stringify({pin,browser:browser.version(),reports}));
}finally{await browser.close();await closeStaticSite(server);}
