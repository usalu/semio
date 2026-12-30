/** 🧱 Rejects unrepresentable column duplication without publishing history. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
const directory=resolve(process.env.IFC_POC_TEST_DIR??join(import.meta.dirname,"🗑️generated/ifc-prototype")),capture=resolve(process.env.IFC_CAPTURE_DIR??join(import.meta.dirname,"🗑️generated"));
const {closeStaticSite,serveStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("beam unrepresentable resize and duplicate preserve original and history",async()=>{
 const {server,origin}=await serveStaticSite(directory),browser=await chromium.launch();
 try{
  const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(10000);
  const original=await readFile(process.env.IFC_BEAM_PREVIEW_FIXTURE??join(capture,"ifc-beam-authored.ifc"));
  const save=async()=>{const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);return readFile((await file.path())!);};
  await page.goto(origin);await page.locator("#language").selectOption("en");await page.waitForFunction(()=>typeof document.querySelector<HTMLInputElement>("#file")?.onchange==="function");
  await page.locator("#file").setInputFiles({name:"beam.ifc",mimeType:"application/x-ifc",buffer:original});await page.locator("#document-filename").getByText("beam.ifc",{exact:true}).waitFor();await page.locator("#entity").selectOption("41");await page.locator("#inspect-geometry").click();await page.locator("#beam-section-fields").waitFor();
  await page.evaluate(()=>{(window as any).__beamStatusEvents=0;new MutationObserver(()=>{(window as any).__beamStatusEvents++;}).observe(document.querySelector("#status")!,{childList:true,subtree:true,characterData:true});});
  const options=await page.locator("#entity option").evaluateAll(nodes=>nodes.map(node=>(node as HTMLOptionElement).value));
  const unchanged=async()=>{expect(await page.locator("#undo").isDisabled()).toBe(true);expect(await page.locator("#redo").isDisabled()).toBe(true);expect(await page.locator("#entity option").evaluateAll(nodes=>nodes.map(node=>(node as HTMLOptionElement).value))).toEqual(options);expect(await page.locator("#entity").inputValue()).toBe("41");expect(await save()).toEqual(original);};
  for(const [language,apply,duplicate,message] of [["en","Apply dimensions","Duplicate beam","The edited beam section cannot be safely displayed."],["de","Abmessungen übernehmen","Träger duplizieren","Der geänderte Trägerquerschnitt kann nicht sicher dargestellt werden."]] as const){
   await page.locator("#language").selectOption(language);await page.locator("#beam-section-width").fill("1e-20");const resizeMarker=await page.evaluate(()=>(window as any).__beamStatusEvents);await page.getByRole("button",{name:apply,exact:true}).click();await page.waitForFunction(({expected,marker})=>document.querySelector("#status")?.textContent===expected&&(window as any).__beamStatusEvents>marker,{expected:message,marker:resizeMarker});await unchanged();
   const details=page.locator("#duplicate-wall");if(!await details.evaluate((node:HTMLDetailsElement)=>node.open))await details.locator("summary").click();await page.locator("#duplicate-wall-x").fill("1e20");await page.locator("#duplicate-wall-y").fill("0");const duplicateMarker=await page.evaluate(()=>(window as any).__beamStatusEvents);await page.getByRole("button",{name:duplicate,exact:true}).click();await page.waitForFunction(({expected,marker})=>document.querySelector("#status")?.textContent===expected&&(window as any).__beamStatusEvents>marker,{expected:message,marker:duplicateMarker});await unchanged();
  }
 }finally{await browser.close();await closeStaticSite(server);}
},35000);
