/** ♿ Audits an authentic reported slab quantity with the keyboard and both locales. */
import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

const [directory,pin]=process.argv.slice(-2);
assert.equal((await inspectStandaloneIfcPages(directory)).sha256,pin);
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
const {origin,server}=await serveStaticSite(directory);
const reports=[];
let browser;

try {
  browser=await chromium.launch();
  const axe=createRequire(import.meta.url).resolve("axe-core");
  for (const [width,locale,edit,scope] of [[390,"de","275,5","ändert die Modellgeometrie nicht"],[1280,"en","275","does not change model geometry"]]) {
    const page=await browser.newPage({viewport:{width,height:900},hasTouch:width===390});
    try {
      await page.goto(origin);
      await page.addScriptTag({path:axe});
      const language=page.locator("#language");
      assert.equal(await language.inputValue(),"");
      await language.selectOption(locale);
      await page.locator("#file:visible").setInputFiles(fixture);
      await page.locator("#entity-search:enabled").fill("44");
      await page.locator('#entity option[value="44"]').waitFor({state:"attached"});
      await page.locator("#entity").selectOption("44");
      await page.locator("#inspect-properties").press("Enter");
      const selector=page.locator("#property-selector");
      await page.locator('#property-selector option[value="o:57:56:54"]').waitFor({state:"attached"});
      await selector.selectOption("o:57:56:54");
      await page.locator("#earlier-property-check").press("Space");
      const apply=page.locator("#property-apply:enabled");
      await apply.waitFor();
      const value=page.locator("#property-number"),note=page.locator("#earlier-quantity-note");
      assert.ok(await note.isVisible());
      assert.ok((await note.textContent()).includes(scope));
      assert.deepEqual((await value.getAttribute("aria-describedby")).split(/\s+/u),["property-type","earlier-quantity-note"]);
      const label=(await page.locator("#property-number-label").textContent()).trim();
      const nameMatches=await page.getByRole("textbox",{name:label,exact:true}).evaluateAll(nodes=>nodes.some(node=>node.id==="property-number"));
      assert.equal(nameMatches,true,await value.ariaSnapshot());
      assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),width);
      const violations=await page.evaluate(async ()=>(await axe.run()).violations.map(({id,nodes})=>[id,nodes.map(node=>node.target)]));
      assert.deepEqual(violations,[]);
      await value.focus();
      await value.press("ControlOrMeta+a");
      await value.pressSequentially(edit);
      assert.equal(await value.inputValue(),edit);
      await apply.press("Enter");
      await page.locator("#undo:enabled").waitFor();
      await page.locator("#inspect-properties:enabled").press("Enter");
      await page.locator('#property-selector option[value="o:50:49:45"]').waitFor({state:"attached"});
      await selector.selectOption("o:50:49:45");
      assert.ok(await note.isHidden());
      assert.equal(await value.getAttribute("aria-describedby"),"property-type");
      reports.push({width,locale,keyboardApply:true,descriptionRetained:true,violations:violations.length});
    } finally {await page.close();}
  }
  assert.equal((await inspectStandaloneIfcPages(directory)).sha256,pin);
  console.log(JSON.stringify({pin,browser:browser.version(),reports}));
} finally {await browser?.close();await closeStaticSite(server);}
