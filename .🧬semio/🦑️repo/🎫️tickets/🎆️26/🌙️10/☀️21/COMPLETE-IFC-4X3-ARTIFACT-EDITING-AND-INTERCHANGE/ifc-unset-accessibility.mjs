/** ♿ Audits the explicit IFC type chooser on small screens in both supported locales. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import { text } from "./ifc-logical-fixture.ts";

const directory=resolve(process.argv[2]);
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);
const {origin,server}=await serveStaticSite(directory);
const browser=await chromium.launch();
try{
  const page=await browser.newPage({viewport:{width:390,height:844},hasTouch:true});
  await page.goto(origin);
  await page.addScriptTag({path:createRequire(import.meta.url).resolve("axe-core")});
  const audit=async()=>{
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),390);
    assert.deepEqual(await page.evaluate(async ()=>(await axe.run()).violations.map(({id,nodes})=>[id,nodes.map(node=>node.target)])),[]);
  };
  const language=page.locator("#language");
  await language.selectOption("en");
  await page.locator("#editor").waitFor({state:"visible"});
  const buffer=Buffer.from(text.replace("IFCLOGICAL(.U.)","$"));
  await page.locator("#file").setInputFiles({name:"unset.ifc",mimeType:"application/x-ifc",buffer});
  await page.locator("#entity").selectOption("16");
  await page.locator("#inspect-properties").click();
  await page.locator("#property-selector").selectOption("17");
  const type=page.locator("#property-set-type");
  assert.match(await type.ariaSnapshot(),/combobox "Property type"/u);
  assert.equal(await type.inputValue(),"");
  await audit();
  await language.selectOption("de");
  assert.match(await type.ariaSnapshot(),/combobox "Eigenschaftstyp"/u);
  await type.selectOption("IFCLOGICAL");
  await type.focus();
  await type.press("Tab");
  assert.equal(await page.evaluate(()=>document.activeElement?.id),"property-boolean");
  assert.equal(await page.locator("#property-boolean").inputValue(),"U");
  await audit();
  console.log("The IFC unset type chooser passed EN/DE accessible name, keyboard, and axe checks at 390 px.");
}finally{await browser.close();await closeStaticSite(server);}
