import { expect,test } from "bun:test";
import { createRequire } from "node:module";
import { chromium } from "playwright";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";

const directory=process.env.IFC_POC_TEST_DIR!, pin=process.env.IFC_POC_TEST_MANIFEST!;
const source=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🏥️wellness-center-sama-street-level/🏥️wellness-center-sama-street-level.ifc");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("Identifier local-copy editor has bilingual keyboard and screen-reader access",async()=>{
  expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(pin);
  const {origin,server}=await serveStaticSite(directory), browser=await chromium.launch();
  try{
    for(const [language,width,buttonName] of [["en",390,"Edit as a local copy"],["de",1280,"Als lokale Kopie bearbeiten"]] as const){
      const page=await browser.newPage({viewport:{width,height:900}});
      try{
        await page.goto(origin);
        await page.locator("#language").selectOption(language);
        await page.locator("#editor").waitFor({state:"visible"});
        await page.locator("#file").setInputFiles(source);
        await page.locator("#entity").selectOption("246");
        await page.locator("#inspect-properties").click();
        await page.locator("#property-selector").selectOption("o:351:324:323");
        const command=page.getByRole("button",{name:buttonName});
        await command.press("Enter");
        const field=page.locator("#property-value");
        expect(await page.evaluate(()=>document.activeElement?.id)).toBe("property-value");
        expect(await field.getAttribute("readonly")).toBeNull();
        expect(await page.locator("#earlier-property-fork").getAttribute("aria-describedby")).toBe("earlier-property-fork-note");
        expect(await page.locator("#earlier-property-fork-note").isVisible()).toBe(true);
        await page.addScriptTag({path:createRequire(import.meta.url).resolve("axe-core")});
        const markup=await page.evaluate(async()=>{
          const {axe}=window as unknown as {axe:{run():Promise<{violations:{id:string}[]}>}};
          return {width:document.documentElement.scrollWidth,violations:(await axe.run()).violations.map(item=>item.id)};
        });
        expect(markup).toEqual({width,violations:[]});
        await page.locator("#earlier-property-fork-cancel").press("Enter");
        expect(await page.evaluate(()=>document.activeElement?.id)).toBe("earlier-property-fork");
        expect(await field.getAttribute("readonly")).toBe("");
      }finally{await page.close();}
    }
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
