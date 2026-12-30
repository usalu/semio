import {expect,test} from "bun:test";
import {chromium} from "playwright";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import vectors from "./ifc-wall-opening-author-cases.json";
const directory=resolve(process.env.IFC_POC_TEST_DIR??join(import.meta.dirname,"🗑️generated/ifc-prototype"));
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
for(const mode of ["property","opening"] as const)test(mode+" successful submit permits selection without a draft prompt",async()=>{
 const {server,origin}=await serveStaticSite(directory),browser=await chromium.launch();
 try{const page=await browser.newPage({viewport:{width:1200,height:900}});page.setDefaultTimeout(10000);await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#sample").click();const entity=page.locator("#entity");await entity.selectOption("16");
 if(mode==="property"){await page.locator("#create-property summary").click();await page.locator("#create-property-set").fill("Inspection");await page.locator("#create-property-name").fill("Submitted value");await page.locator("#create-property-type").selectOption("IFCLABEL");await page.locator("#create-property-value").fill("hello");await page.locator("#create-property-apply").click();await page.waitForFunction(()=>[...document.querySelectorAll("#property-selector option")].some(x=>x.textContent?.includes("Submitted value")));}
 else {await page.locator("#opening-title").click();const [x,y,z]=vectors.opening.localOrigin,{length,thickness,height}=vectors.opening;for(const [field,value] of Object.entries({x,y,z,length,thickness,height}))await page.locator("#opening-"+field).fill(String(value));await page.locator("#opening-apply").click();await page.waitForFunction(()=>!(document.querySelector<HTMLButtonElement>("#undo")?.disabled)&&!(document.querySelector<HTMLButtonElement>("#export")?.disabled));}
 const target=await entity.evaluate((el:HTMLSelectElement)=>[...el.options].find(x=>x.value&&x.value!==el.value)?.value);expect(target).toBeDefined();await entity.selectOption(target!);expect(await page.locator("#diagnostic-navigation-confirm").isVisible()).toBe(false);expect(await entity.inputValue()).toBe(target);
 }finally{await browser.close();await closeStaticSite(server);}
},60000);
