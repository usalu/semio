/** 🌐 Bounded German IFC2X3 UI recheck, history, owner navigation and cancellation probe. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {assertWebIfcIntegrityV1} from "./native-source-webifc-integrity";
import lock from "./ifc-webifc-oracle-lock.json";
const site=resolve(import.meta.dirname,"🗑️generated/held-label-ui"),fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc"),{serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("German retained label supports exact history and safe cancellation/navigation",async()=>{
 const source=await Bun.file(fixture).text(),{origin,server}=await serveStaticSite(site),browser=await chromium.launch();
 try{
  const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(7500);
  await page.addInitScript(()=>{
   const w=window as any;w.heldCancel={armed:false,fired:false};const post=Worker.prototype.postMessage;
   Worker.prototype.postMessage=function(data:any,...rest:any[]){
    if(w.heldCancel.armed&&data?.kind==="held-label-recheck"){w.heldCancel.armed=false;queueMicrotask(()=>{const cancel=document.querySelector("#earlier-property-cancel") as HTMLButtonElement|null;if(cancel&&!cancel.hidden){w.heldCancel.fired=true;cancel.click()}})}
    return Reflect.apply(post,this,[data,...rest]);
   };
  });
  const open=async()=>{await page.goto(origin);await page.locator("#language").selectOption("de");await page.locator("#editor").waitFor();await page.locator("#file").setInputFiles(fixture);await page.locator("#entity-search:enabled").fill("44");await page.locator('#entity option[value="44"]').waitFor({state:"attached"});await page.locator("#entity").selectOption("44")};
  const draft=async()=>{await page.locator("#inspect-properties").click();await page.locator('#property-selector option[value="o:50:49:47"]').waitFor({state:"attached"});await page.locator("#property-selector").selectOption("o:50:49:47");await page.locator("#earlier-property-check").click();await page.locator("#property-apply:enabled").waitFor();await page.locator("#property-value").fill("Offener Entwurf")};
  const material=async()=>{await page.locator("#inspect-materials").click();await page.locator('#material-rows button[data-material-id="52"]').waitFor({state:"visible"});await page.locator("#material-create-title").click();await page.locator("#material-create-name").fill("Geänderter Beton");await page.locator("#material-create-apply").click();await page.locator("#earlier-property-revalidate").waitFor({state:"visible"})};
  const save=async()=>{const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);return readFile((await file.path())!)};
  await open();await draft();await material();
  const field=page.locator("#property-value"),retry=page.locator("#earlier-property-revalidate");
  expect(await retry.textContent()).toBe("Entwurf erneut prüfen");expect(await field.inputValue()).toBe("Offener Entwurf");expect(await field.evaluate(e=>(e as HTMLTextAreaElement).readOnly)).toBe(true);
  await retry.focus();await retry.click();await page.locator("#property-apply:enabled").waitFor();expect(await field.evaluate(e=>document.activeElement===e)).toBe(true);
  await page.locator("#property-apply").click();await page.waitForFunction(()=>document.querySelector("#property-status")?.textContent?.includes("Eigenschaft aktualisiert"));
  const changed=source.replace("#52=IFCMATERIAL('concrete_reinforced_in-situ');","#52=IFCMATERIAL('Ge\\X2\\00E4\\X0\\nderter Beton');").replace("IFCLABEL('REI30')","IFCLABEL('Offener Entwurf')"),materialOnly=source.replace("#52=IFCMATERIAL('concrete_reinforced_in-situ');","#52=IFCMATERIAL('Ge\\X2\\00E4\\X0\\nderter Beton');");
  expect((await save()).toString()).toBe(changed);
  await page.locator("#undo:enabled").click();await page.locator("#redo:enabled").waitFor();expect((await save()).toString()).toBe(materialOnly);
  await page.locator("#undo:enabled").click();expect((await save()).toString()).toBe(source);
  await page.locator("#redo:enabled").click();expect((await save()).toString()).toBe(materialOnly);
  await page.locator("#redo:enabled").click();const output=await save();expect(output.toString()).toBe(changed);
  const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");for(const name of Object.keys(lock.files))assertWebIfcIntegrityV1(name,await readFile(resolve(pkg,name)));
  const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();try{const id=api.OpenModel(output);try{expect(api.GetLine(id,47).NominalValue.value).toBe("Offener Entwurf");expect(api.GetLine(id,52).Name.value).toBe("Geänderter Beton")}finally{api.CloseModel(id)}}finally{api.Dispose()}
  await open();await draft();await material();
  await page.locator("#entity-search").fill("215");await page.locator('#entity option[value="215"]').waitFor({state:"attached"});await page.locator("#entity").selectOption("215");
  await page.locator("#diagnostic-navigation-confirm[open]").waitFor();await page.locator("#diagnostic-navigation-keep").click();expect(await page.locator("#entity").inputValue()).toBe("44");expect(await field.inputValue()).toBe("Offener Entwurf");
  await page.evaluate(()=>{(window as any).heldCancel.armed=true});await retry.click();await page.waitForFunction(()=>(window as any).heldCancel.fired);
  expect(await field.inputValue()).toBe("Offener Entwurf");expect(await field.evaluate(e=>(e as HTMLTextAreaElement).readOnly)).toBe(true);expect(await page.locator("#property-apply").isDisabled()).toBe(true);expect((await save()).toString()).toBe(materialOnly);
  await page.locator("#entity").selectOption("215");await page.locator("#diagnostic-navigation-confirm[open]").waitFor();await page.locator("#diagnostic-navigation-discard").click();expect(await page.locator("#entity").inputValue()).toBe("215");expect(await retry.isHidden()).toBe(true);
 }finally{await browser.close();await closeStaticSite(server)}
},60000);
