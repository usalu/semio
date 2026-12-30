/** 🏷️ Checks three-state property creation and native history in the compiled editor. */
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
const vectorBytes=await readFile(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/🏗️authoring/property-logical-cases.json"));
const vector=JSON.parse(vectorBytes.toString("utf8"));
if(createHash("sha256").update(vectorBytes).digest("hex")!=="3281bde61c36483850aedf98390c64b0173df6c62fbf7cb3ff4a8cef476ca511")throw Error("Logical authoring vector changed");

test("native IFC4.3 creation distinguishes logical unknown from Boolean",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(4500);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption("16");
    await page.locator("#create-property summary").click();
    const type=page.locator("#create-property-type"), choice=page.locator("#create-property-boolean");
    const unknown=page.locator("#create-property-boolean-unknown"), property=page.locator("#property-boolean");
    const save=async()=>{
      const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
      return readFile(await download.path());
    };
    const source=await save();
    const setName=page.locator("#create-property-set");
    await setName.fill("DecisionLog");
    await type.selectOption("IFCBOOLEAN");
    expect(await type.locator("option[value=IFCLOGICAL]").count()).toBe(1);
    expect(await unknown.evaluate((option:HTMLOptionElement)=>({disabled:option.disabled,hidden:option.hidden}))).toEqual({disabled:true,hidden:true});
    await type.selectOption("IFCLOGICAL");
    expect(await choice.inputValue()).toBe("U");
    expect(await unknown.textContent()).toBe("Unknown");
    expect(await unknown.evaluate((option:HTMLOptionElement)=>({disabled:option.disabled,hidden:option.hidden}))).toEqual({disabled:false,hidden:false});
    await page.locator("#language").selectOption("de");
    expect(await unknown.textContent()).toBe("Unbekannt");
    expect(await choice.inputValue()).toBe("U");
    const versions=[source];
    for(const entry of vector.valid){
      await page.locator("#create-property-name").fill("Decision "+entry.value);
      await choice.selectOption(entry.value);
      await page.locator("#create-property-apply").click();
      const bytes=await save();
      versions.push(bytes);
      expect(bytes.toString()).toContain(entry.wire);
      expect(await property.inputValue()).toBe(entry.value);
    }
    await type.selectOption("IFCBOOLEAN");
    expect(await choice.inputValue()).toBe("T");
    expect(await unknown.evaluate((option:HTMLOptionElement)=>({disabled:option.disabled,hidden:option.hidden}))).toEqual({disabled:true,hidden:true});
    let firstHistory = true;
    const history = async (id: "undo" | "redo") => {
      const button = page.locator("#" + id), dialog = page.locator("#diagnostic-navigation-confirm");
      await button.click();
      if (firstHistory) {
        firstHistory = false;
        expect(await dialog.isVisible()).toBe(true);
        const draft = await type.inputValue();
        await page.locator("#diagnostic-navigation-keep").click();
        expect(await type.inputValue()).toBe(draft);
        expect(await save()).toEqual(versions.at(-1)!);
        await button.click();
        expect(await dialog.isVisible()).toBe(true);
      }
      if (await dialog.isVisible()) await page.locator("#diagnostic-navigation-discard").click();
    };
    for(const previous of versions.slice(0,-1).reverse()){
      await history("undo");
      expect(await save()).toEqual(previous);
    }
    for(const expected of versions.slice(1)){
      await history("redo");
      expect(await save()).toEqual(expected);
    }
    const last=versions.at(-1)!;
    await page.locator("#file").setInputFiles({name:"logical.ifc",mimeType:"application/x-ifc",buffer:last});
    await page.locator("#replace-model-confirm").click();
    await page.locator("#replace-model").waitFor({state:"hidden"});
    await page.locator("#entity").selectOption("16");
    await page.locator("#inspect-properties").click();
    await page.locator("#property-selector").selectOption({label:"DecisionLog · Decision U"});
    expect(await property.inputValue()).toBe("U");
    expect(await save()).toEqual(last);
    if(process.env.IFC_LOGICAL_AUTHOR_CAPTURE) await writeFile(process.env.IFC_LOGICAL_AUTHOR_CAPTURE,last,{flag:"wx"});
  }finally{
    await browser.close();
    await closeStaticSite(server);
  }
},60000);
