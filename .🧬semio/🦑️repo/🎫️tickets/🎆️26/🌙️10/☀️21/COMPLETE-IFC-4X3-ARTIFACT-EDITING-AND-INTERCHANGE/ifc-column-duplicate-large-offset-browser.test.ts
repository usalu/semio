/** 🧱 Rejects unrepresentable column duplication without publishing history. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
const directory=resolve(process.env.IFC_POC_TEST_DIR??join(import.meta.dirname,"🗑️generated/ifc-prototype")),capture=resolve(process.env.IFC_CAPTURE_DIR??join(import.meta.dirname,"🗑️generated"));
const {closeStaticSite,serveStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("huge finite column duplicate reports unrepresentable geometry without publishing",async()=>{
 const {server,origin}=await serveStaticSite(directory),browser=await chromium.launch();
 try{
  const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(10000);
  const original=await readFile(process.env.IFC_COLUMN_DUPLICATE_CAPTURE??join(capture,"ifc-column-axis-pair-before.ifc"));
  const save=async()=>{const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);return readFile((await file.path())!);};
  await page.goto(origin);await page.locator("#language").selectOption("en");await page.waitForFunction(()=>typeof document.querySelector<HTMLInputElement>("#file")?.onchange==="function");
  await page.locator("#file").setInputFiles({name:"columns.ifc",mimeType:"application/x-ifc",buffer:original});await page.locator("#document-filename").getByText("columns.ifc",{exact:true}).waitFor();await page.locator("#entity").selectOption("39");await page.locator("#inspect-geometry").click();
  const options=await page.locator("#entity option").evaluateAll(nodes=>nodes.map(node=>(node as HTMLOptionElement).value));
  const attempt=async(language:"en"|"de",label:string,message:string)=>{await page.locator("#language").selectOption(language);const details=page.locator("#duplicate-wall");if(!await details.evaluate((node:HTMLDetailsElement)=>node.open))await details.locator("summary").click();await page.locator("#duplicate-wall-x").fill("1e20");await page.locator("#duplicate-wall-y").fill("0");await page.getByRole("button",{name:label,exact:true}).click();await page.waitForFunction(expected=>document.querySelector("#status")?.textContent===expected,message);expect(await page.locator("#undo").isDisabled()).toBe(true);expect(await page.locator("#redo").isDisabled()).toBe(true);expect(await page.locator("#entity option").evaluateAll(nodes=>nodes.map(node=>(node as HTMLOptionElement).value))).toEqual(options);expect(await page.locator("#entity").inputValue()).toBe("39");expect(await save()).toEqual(original);};
  await attempt("en","Duplicate column","The edited column section cannot be safely displayed.");
  await attempt("de","Stütze duplizieren","Der geänderte Stützenquerschnitt kann nicht sicher dargestellt werden.");
 }finally{await browser.close();await closeStaticSite(server);}
},35000);
