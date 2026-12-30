/** 📝 Verifies browser authoring, history and reopen for native IFC text and identifiers. */
import { expect,test } from "bun:test";
import { readFile,writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { createHash } from "node:crypto";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";

const directory=process.env.IFC_POC_TEST_DIR;
if(!directory) throw Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);
const vectorBytes=await readFile(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/🏗️authoring/property-text-cases.json"));
const vector=JSON.parse(vectorBytes.toString("utf8"));
if(createHash("sha256").update(vectorBytes).digest("hex")!=="bde8575129f7569c199a2dfe3f76fc4a70bf8b6958d3dfe44d3a4148c767f7c5")throw Error("Text authoring vector changed");

test("native IFC text authoring keeps multiline Unicode and identifier domains",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(5000);
    await page.goto(origin);
    await page.locator("#language").selectOption("de");
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption("16");
    await page.locator("#create-property summary").click();
    const type=page.locator("#create-property-type"), name=page.locator("#create-property-name");
    const text=page.locator("#create-property-text"), single=page.locator("#create-property-value");
    const apply=page.locator("#create-property-apply"), value=page.locator("#property-value");
    const save=async()=>{
      const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
      return readFile(await download.path());
    };
    const source=await save();
    const versions=[source];
    expect(await type.locator("option[value=IFCTEXT]").textContent({timeout:1500})).toBe("Mehrzeiliger Text");
    expect(await type.locator("option[value=IFCIDENTIFIER]").textContent()).toBe("Kennung");
    await page.locator("#create-property-set").fill("ExchangeText");
    await type.selectOption("IFCIDENTIFIER");
    await name.fill("Rejected");
    const invalid="🏗".repeat(vector.identifierWidth+1);
    await single.fill(invalid);
    await apply.click();
    await page.locator("#status").getByText("Geben Sie höchstens 255 Zeichen für eine IFC-Kennung ein.",{exact:false}).waitFor();
    expect(await single.inputValue()).toBe(invalid);
    expect(await page.locator("#undo").isDisabled()).toBe(true);
    expect(await save()).toEqual(source);
    for(const entry of vector.valid){
      await name.fill(entry.name);
      await type.selectOption(entry.type);
      const input=entry.type==="IFCTEXT"?text:single;
      expect(await input.isVisible()).toBe(true);
      await input.fill(entry.value);
      await apply.click();
      const bytes=await save();
      versions.push(bytes);
      expect(bytes.toString()).toContain(entry.type+"(");
      expect(await value.inputValue()).toBe(entry.value);
    }
    for(const previous of versions.slice(0,-1).reverse()){
      await page.locator("#undo").click();
      expect(await save()).toEqual(previous);
    }
    for(const next of versions.slice(1)){
      await page.locator("#redo").click();
      expect(await save()).toEqual(next);
    }
    const last=versions.at(-1)!;
    await page.locator("#file").setInputFiles({name:"exchange-text.ifc",mimeType:"application/x-ifc",buffer:last});
    await page.locator("#replace-model-confirm").click();
    await page.locator("#replace-model").waitFor({state:"hidden"});
    await page.locator("#entity").selectOption("16");
    await page.locator("#inspect-properties").click();
    for(const entry of vector.valid){
      await page.locator("#property-selector").selectOption({label:"ExchangeText · "+entry.name});
      expect(await value.inputValue()).toBe(entry.value);
    }
    expect(await save()).toEqual(last);
    if(process.env.IFC_TEXT_AUTHOR_CAPTURE) await writeFile(process.env.IFC_TEXT_AUTHOR_CAPTURE,last,{flag:"wx"});
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
