/** ♿ Verifies the IFC reinforcing preview controls in two languages and viewport sizes. */
import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

const [directory,pin]=process.argv.slice(-2);
assert.equal((await inspectStandaloneIfcPages(directory)).sha256,pin);
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/reinforcing-assembly.ifc");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
const {origin,server}=await serveStaticSite(directory);
let browser;
const reports=[];
try{
  browser=await chromium.launch();
  const axe=createRequire(import.meta.url).resolve("axe-core");
  for(const width of [390,1280]){
    const page=await browser.newPage({viewport:{width,height:900},locale:"de-CH",hasTouch:width===390});
    try{
      await page.goto(origin);
      await page.addScriptTag({path:axe});
      const audit=async()=>{
        assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),width);
        assert.deepEqual(await page.evaluate(async ()=>(await axe.run()).violations.map(({id,nodes})=>[id,nodes.map(node=>node.target)])),[]);
      };
      const language=page.locator("#language");
      assert.equal(await language.inputValue(),"");
      await language.selectOption("en");
      await page.locator("#file:visible").setInputFiles(fixture);
      await page.locator("#entity-search:enabled").fill("248");
      await page.locator('#entity option[value="248"]').waitFor({state:"attached"});
      await page.locator("#entity").selectOption("248");
      const button=page.getByRole("button",{name:"Show selected swept directrix",exact:true});
      const info=page.locator("#swept-directrix-info");
      assert.equal(await button.getAttribute("aria-describedby"),"swept-directrix-info");
      assert.match(await info.textContent(),/source centerline/u);
      assert.equal(await button.getAttribute("aria-pressed"),"false");
      await audit();
      await button.focus();
      await button.press("Space");
      await page.waitForFunction(()=>document.querySelector("#swept-directrix")?.getAttribute("aria-pressed")==="true");
      assert.equal(await page.evaluate(()=>document.activeElement?.id),"swept-directrix");
      await audit();
      await language.selectOption("de");
      const german=page.getByRole("button",{name:"Gewählte geführte Mittellinie anzeigen",exact:true});
      assert.equal(await german.getAttribute("aria-pressed"),"true");
      assert.match(await info.textContent(),/Quellmittellinie/u);
      await audit();
      await german.focus();
      await german.press("Enter");
      assert.equal(await german.getAttribute("aria-pressed"),"false");
      await audit();
      reports.push({width,locales:["en","de"],keyboard:true,localeChangePreservedPreview:true});
    }finally{await page.close();}
  }
  assert.equal((await inspectStandaloneIfcPages(directory)).sha256,pin);
  console.log(JSON.stringify({pin,browser:browser.version(),reports}));
}finally{await browser?.close();await closeStaticSite(server);}
