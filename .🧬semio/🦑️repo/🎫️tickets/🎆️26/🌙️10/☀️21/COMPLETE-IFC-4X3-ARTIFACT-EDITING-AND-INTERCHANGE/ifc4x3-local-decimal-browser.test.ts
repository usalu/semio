import { expect,test } from "bun:test";
import { readFile,writeFile } from "node:fs/promises";
import { chromium } from "playwright";
import { join,resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";
import vector from "./ifc4x3-local-decimal-cases.json";

const directory=process.env.IFC_POC_TEST_DIR!, pin=process.env.IFC_POC_TEST_MANIFEST!;
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("IFC4.3 scalar drafts retain the language used to type each value",async()=>{
  expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(pin);
  const {origin,server}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    await page.goto(origin);
    const language=page.locator("#language"), number=page.locator("#property-number"), property=page.locator("#property-selector");
    const undo=page.locator("#undo"), redo=page.locator("#redo");
    const download=async()=>{
      const [saved]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    const defaultSource=await readFile(join(directory,"wall.ifc"),"utf8");
    const tail=defaultSource.lastIndexOf("ENDSEC;");
    const original=Buffer.from(defaultSource.slice(0,tail)+[
      "#17=IFCPROPERTYSINGLEVALUE('Existing',$,IFCREAL(0.25),$);",
      "#18=IFCPROPERTYSINGLEVALUE('Unset',$,$,$);",
      "#20=IFCPROPERTYSET('0PPPPPPPPPPPPPPPPPPPPP',$,'Draft Test',$,(#17,#18));",
      "#21=IFCRELDEFINESBYPROPERTIES('0RRRRRRRRRRRRRRRRRRRRR',$,$,$,(#16),#20);",
      "",
    ].join("\n")+defaultSource.slice(tail));
    await language.selectOption("de");
    await page.locator("#editor").waitFor({state:"visible"});
    await page.locator("#file").setInputFiles({name:"draft-language.ifc",mimeType:"application/x-ifc",buffer:original});
    await page.locator("#entity").selectOption(vector.product,{timeout:5000}).catch(async cause=>{
      throw Error("Fixture load status: "+await page.locator("#status").textContent(),{cause});
    });
    await page.locator("#inspect-properties").click();
    await property.selectOption(vector.existing.id);
    await number.fill(vector.existing.typed);
    await language.selectOption("en");
    expect(await number.inputValue()).toBe(vector.existing.typed);
    await page.locator("#property-apply").click();
    const existing=await download();
    expect(existing.toString()).toMatch(/^#17=.*IFCREAL\((?:0\.375|375\.E-3)\)/mu);
    expect(await undo.isEnabled()).toBe(true);
    await undo.click();
    expect(await download()).toEqual(original);
    for(const [index,invalid] of vector.existing.refused.entries()){
      await language.selectOption(index===0?"en":"de");
      await number.fill(invalid);
      await page.locator("#property-apply").click();
      expect(await download()).toEqual(original);
      expect(await redo.isEnabled()).toBe(true);
    }
    await redo.click();
    expect(await page.locator("#diagnostic-navigation-confirm").isVisible()).toBe(true);
    const refusedDraft = await number.inputValue();
    await page.locator("#diagnostic-navigation-keep").click();
    expect(await number.inputValue()).toBe(refusedDraft);
    expect(await download()).toEqual(original);
    await redo.click();
    await page.locator("#diagnostic-navigation-discard").click();
    expect(await download()).toEqual(existing);
    await property.selectOption(vector.unset.id);
    await page.locator("#property-set-type").selectOption("IFCREAL");
    await language.selectOption("de");
    await number.fill(vector.unset.typed);
    await language.selectOption("en");
    expect(await number.inputValue()).toBe(vector.unset.typed);
    await page.locator("#property-apply").click();
    const assigned=await download();
    expect(assigned.toString()).toMatch(/^#18=.*IFCREAL\((?:-1\.25|-125\.E-2)\)/mu);
    await page.locator("#create-property summary").click();
    await page.locator("#create-property-set").fill(vector.create.set);
    await page.locator("#create-property-name").fill(vector.create.name);
    await page.locator("#create-property-type").selectOption("IFCREAL");
    await language.selectOption("de");
    const createdValue=page.locator("#create-property-value");
    await createdValue.fill(vector.create.typed);
    await language.selectOption("en");
    expect(await createdValue.inputValue()).toBe(vector.create.typed);
    await page.locator("#create-property-apply").click();
    const complete=await download();
    expect(complete.toString()).toMatch(/IFCPROPERTYSINGLEVALUE\('New real',\$,IFCREAL\((?:2\.75|275\.E-2)\)/u);
    await undo.click();
    expect(await download()).toEqual(assigned);
    await redo.click();
    expect(await download()).toEqual(complete);
    if(process.env.IFC_LOCAL_DECIMAL_CAPTURE){
      await writeFile(join(process.env.IFC_LOCAL_DECIMAL_CAPTURE,"ifc4x3-local-decimal-original.ifc"),original);
      await writeFile(join(process.env.IFC_LOCAL_DECIMAL_CAPTURE,"ifc4x3-local-decimal-edited.ifc"),complete);
    }
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
