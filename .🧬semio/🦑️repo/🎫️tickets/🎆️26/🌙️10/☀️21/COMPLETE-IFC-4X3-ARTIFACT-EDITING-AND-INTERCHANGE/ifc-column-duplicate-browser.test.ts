/** 🧬 Duplicates a private column and refuses unsupported associations. */
import {expect,test} from "bun:test";
import {readFile,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
const directory=resolve(process.env.IFC_POC_TEST_DIR??join(import.meta.dirname,"🗑️generated/ifc-prototype")),capture=resolve(process.env.IFC_CAPTURE_DIR??join(import.meta.dirname,"🗑️generated"));
const {closeStaticSite,serveStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("duplicate a private column and refuse unsupported associations",async()=>{
 const {server,origin}=await serveStaticSite(directory),browser=await chromium.launch();
 try{const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(7500);const before=await readFile(process.env.IFC_COLUMN_DUPLICATE_CAPTURE??join(capture,"ifc-column-axis-pair-before.ifc")),material=await readFile(process.env.IFC_COLUMN_MATERIAL_CAPTURE??join(capture,"ifc-column-material-unique-before.ifc"));
  const connected = process.env.IFC_COLUMN_DUPLICATE_REFUSE_CONNECTED === "1";
  const unsupported = connected ? Buffer.from(material.toString().replace(/ENDSEC;\r?\n(?=END-ISO)/u, ending => "#999=IFCRELCONNECTSELEMENTS('0NNNNNNNNNNNNNNNNNNNNN',$,$,$,$,#39,#50);\n" + ending)) : material;
  if (connected) expect(unsupported).not.toEqual(material);
  const save=async()=>{const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);return readFile((await download.path())!);};
  const open=async(name:string,buffer:Buffer)=>{await page.locator("#file").setInputFiles({name,mimeType:"application/x-ifc",buffer});await page.locator("#document-filename").getByText(name,{exact:true}).waitFor();await page.locator("#entity").selectOption("39");await page.locator("#inspect-geometry").click();await page.getByText("Duplicate column",{exact:true}).first().waitFor();};
  await page.goto(origin);await page.locator("#language").selectOption("en");await page.waitForFunction(()=>typeof document.querySelector<HTMLInputElement>("#file")?.onchange==="function");await open("columns.ifc",before);
  await page.getByText("Duplicate column",{exact:true}).first().click();await page.locator("#duplicate-wall-x").fill("1");await page.locator("#duplicate-wall-y").fill("2");await page.getByRole("button",{name:"Duplicate column",exact:true}).click();const copied=await save(),ids=[...copied.toString().matchAll(/^#(\d+)=IFCCOLUMN\('([^']+)'/gm)];expect(ids).toHaveLength(3);const copy=ids.find(x=>x[2]!=="0JJJJJJJJJJJJJJJJJJJJJ"&&x[2]!=="0LLLLLLLLLLLLLLLLLLLLL")!;expect(await page.locator("#entity").inputValue()).toBe(copy[1]);await page.locator("#undo").click();expect(await save()).toEqual(before);await page.locator("#redo").click();expect(await save()).toEqual(copied);await writeFile(join(capture,"ifc-column-duplicate-browser.ifc"),copied);
  await page.locator("#language").selectOption("de");expect(await page.getByText("Stütze duplizieren",{exact:true}).first().isVisible()).toBe(true);await page.locator("#language").selectOption("en");await open("unsupported.ifc",unsupported);await page.getByText("Duplicate column",{exact:true}).first().click();await page.locator("#duplicate-wall-x").fill("1");await page.locator("#duplicate-wall-y").fill("2");await page.getByRole("button",{name:"Duplicate column",exact:true}).click();await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.includes("cannot be duplicated safely"));expect(await save()).toEqual(unsupported);
 }finally{await browser.close();await closeStaticSite(server);}
},35000);
