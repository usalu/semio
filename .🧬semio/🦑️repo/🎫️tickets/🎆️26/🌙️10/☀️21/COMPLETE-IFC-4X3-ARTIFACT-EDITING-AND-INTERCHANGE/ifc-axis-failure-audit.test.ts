import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {pathToFileURL} from "node:url";
import {chromium,type Browser} from "playwright";
const directory=resolve(process.env.IFC_POC_TEST_DIR??resolve(import.meta.dirname,"🗑️generated/axis-preview-f")),fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/beam-parametric-cross-section.ifc");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts"),{serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
for(const [locale,expectedUnsupported,expectedEmpty] of [["en","Some reference axes are unsupported.","No reference axes in this model."],["de","Einige Referenzachsen werden nicht unterstützt.","Dieses Modell enthält keine Referenzachsen."]] as const){
 for(const kind of ["unsupported","empty"] as const)test(locale+" "+kind+" axis failure is localized and stays off",async()=>{
  let source=(await readFile(fixture)).toString("utf8");
  if(kind==="unsupported"){const changed=source.replace("#1051= IFCPOLYLINE((#1052,#1053));","#1051= IFCPOLYLINE((#1052,#1053,#1052));");expect(changed).not.toBe(source);source=changed}
  else for(const base of [1000,2000])for(let n=0;n<9;n++){const id=base+100*n,before="(#"+(id+50)+",#"+(id+20)+")",after="(#"+(id+20)+")";expect(source).toContain(before);source=source.replace(before,after)}
  const {origin,server}=await serveStaticSite(directory);let browser:Browser|undefined;
  try{browser=await chromium.launch();const page=await browser.newPage();page.setDefaultTimeout(5000);await page.goto(origin);await page.locator("#language").selectOption(locale);await page.locator("#editor").waitFor({state:"visible"});await page.locator("#file").setInputFiles({name:"axis.ifc",mimeType:"application/octet-stream",buffer:Buffer.from(source)});
   await page.waitForFunction(()=>!(document.querySelector("#reference-axes") as HTMLButtonElement).disabled);await page.locator("#reference-axes").click();
   await page.waitForFunction((message)=>document.querySelector("#status")?.textContent?.includes(message),kind==="unsupported"?expectedUnsupported:expectedEmpty);
   expect(await page.locator("#reference-axes").getAttribute("aria-pressed")).toBe("false");
  }finally{await browser?.close();await closeStaticSite(server)}
 },15000);
}
