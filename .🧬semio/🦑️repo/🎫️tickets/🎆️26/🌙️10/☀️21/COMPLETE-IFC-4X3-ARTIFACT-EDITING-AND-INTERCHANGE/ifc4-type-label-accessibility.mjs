/** ♿ Verifies the Type label impact announcement and keyboard editor in two languages. */
import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

const [directory,pin]=process.argv.slice(-2);
assert.equal((await inspectStandaloneIfcPages(directory)).sha256,pin);
const fixture=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏷️psets/🏷️psets.ifc");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
const {origin,server}=await serveStaticSite(directory);
const reports=[];
let browser;

try {
  browser=await chromium.launch();
  const axe=createRequire(import.meta.url).resolve("axe-core");
  for (const [width,locale,scope] of [[390,"de","3 Vorkommen"],[1280,"en","3 occurrences"]]) {
    const page=await browser.newPage({viewport:{width,height:900},hasTouch:width===390});
    try {
      await page.goto(origin);
      await page.addScriptTag({path:axe});
      const language=page.locator("#language");
      assert.equal(await language.inputValue(),"");
      await language.selectOption(locale);
      await page.locator("#file:visible").setInputFiles(fixture);
      await page.locator("#entity-search:enabled").fill("169");
      await page.locator('#entity option[value="169"]').waitFor({state:"attached"});
      await page.locator("#entity").selectOption("169");
      await page.locator("#inspect-properties").press("Enter");
      await page.locator('#property-selector option[value="t:169::168:166"]').waitFor({state:"attached"});
      await page.locator("#property-selector").selectOption("t:169::168:166");
      await page.locator("#earlier-property-check").press("Space");
      const apply=page.locator("#property-apply:enabled");
      await apply.waitFor();
      const impact=page.locator("#earlier-type-scope");
      assert.equal(await impact.getAttribute("role"),"status");
      assert.ok((await impact.textContent()).includes(scope));
      assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),width);
      const violations=await page.evaluate(async ()=>(await axe.run()).violations.map(({id,nodes})=>[id,nodes.map(node=>node.target)]));
      assert.deepEqual(violations,[]);
      const value=page.locator("#property-value");
      await value.focus();
      await value.press("ControlOrMeta+a");
      await value.pressSequentially("W-121");
      assert.equal(await value.inputValue(),"W-121");
      await apply.press("Enter");
      await page.locator("#undo:enabled").waitFor();
      reports.push({width,locale,scope,keyboardApply:true,violations:violations.length});
    } finally {await page.close();}
  }
  assert.equal((await inspectStandaloneIfcPages(directory)).sha256,pin);
  console.log(JSON.stringify({pin,browser:browser.version(),reports}));
} finally {await browser?.close();await closeStaticSite(server);}
