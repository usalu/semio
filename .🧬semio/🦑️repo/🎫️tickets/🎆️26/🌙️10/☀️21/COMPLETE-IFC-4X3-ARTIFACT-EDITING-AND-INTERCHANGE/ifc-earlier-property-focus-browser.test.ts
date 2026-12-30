import { expect,test } from "bun:test";
import { chromium } from "playwright";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";

const directory=process.env.IFC_POC_TEST_DIR!, pin=process.env.IFC_POC_TEST_MANIFEST!;
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🏥️wellness-center-sama-street-level/🏥️wellness-center-sama-street-level.ifc");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("earlier property actions retain keyboard focus through their worker request",async()=>{
  expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(pin);
  const {origin,server}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({viewport:{width:390,height:900}});
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    await page.locator("#file").setInputFiles(fixture);
    await page.locator("#entity").selectOption("246");
    const inspect=page.locator("#inspect-properties");
    await inspect.focus();
    await inspect.press("Enter");
    await page.locator('#property-selector option[value="o:344:318:317"]').waitFor({state:"attached"});
    const inspectFocused=await page.evaluate(()=>document.activeElement?.id);
    await page.locator("#property-selector").selectOption("o:344:318:317");
    const check=page.locator("#earlier-property-check");
    await check.focus();
    await check.press("Space");
    await page.locator("#property-apply:enabled").waitFor();
    const checkFocused=await page.evaluate(()=>document.activeElement?.id);
    expect([inspectFocused,checkFocused]).toEqual(["inspect-properties","earlier-property-check"]);
    expect(await page.locator("#property-number").inputValue()).toBe("914.4");
    expect(await page.locator("#undo").isDisabled()).toBe(true);
  }finally{await browser.close();await closeStaticSite(server);}
},60000);

test("a pending earlier property query keeps its command focus and respects a later move",async()=>{
  const {origin,server}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({viewport:{width:390,height:900}});
    await page.addInitScript(()=>{
      const state=window as Window&{ releaseProperties?:()=>void; releaseEligibility?:()=>void };
      const post=Worker.prototype.postMessage;
      Worker.prototype.postMessage=function(message,...args){
        if(message?.kind==="properties"&&!state.releaseProperties){
          state.releaseProperties=()=>Reflect.apply(post,this,[message,...args]);
          return;
        }
        if(message?.kind==="property-scalar-eligibility"&&!state.releaseEligibility){
          state.releaseEligibility=()=>Reflect.apply(post,this,[message,...args]);
          return;
        }
        return Reflect.apply(post,this,[message,...args]);
      };
    });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    await page.locator("#file").setInputFiles(fixture);
    await page.locator("#entity").selectOption("246");
    const inspect=page.locator("#inspect-properties");
    await inspect.focus();
    await inspect.press("Enter");
    await page.waitForFunction(()=>typeof (window as Window&{ releaseProperties?:()=>void }).releaseProperties==="function");
    expect(await inspect.getAttribute("aria-disabled")).toBe("true");
    expect(await inspect.evaluate(button=>document.activeElement===button)).toBe(true);
    await page.locator("#language").focus();
    await page.evaluate(()=>(window as Window&{ releaseProperties?:()=>void }).releaseProperties!());
    await page.locator('#property-selector option[value="o:344:318:317"]').waitFor({state:"attached"});
    expect(await page.evaluate(()=>document.activeElement?.id)).toBe("language");
    expect(await inspect.getAttribute("aria-disabled")).toBeNull();
    await page.locator("#property-selector").selectOption("o:344:318:317");
    const check=page.locator("#earlier-property-check");
    await check.focus();
    await check.press("Space");
    await page.waitForFunction(()=>typeof (window as Window&{ releaseEligibility?:()=>void }).releaseEligibility==="function");
    expect(await check.getAttribute("aria-disabled")).toBe("true");
    expect(await check.evaluate(button=>document.activeElement===button)).toBe(true);
    await page.locator("#language").focus();
    await page.evaluate(()=>(window as Window&{ releaseEligibility?:()=>void }).releaseEligibility!());
    await page.locator("#property-apply:enabled").waitFor();
    expect(await page.evaluate(()=>document.activeElement?.id)).toBe("language");
    expect(await check.getAttribute("aria-disabled")).toBeNull();
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
