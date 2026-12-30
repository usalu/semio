/** ✍️ Verifies localized numeric validation before IFC history and export. */
import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium,type Browser } from "playwright";
import { makeRatioFixture } from "./ifc-ratio-property-fixture.ts";
import vectors from "./ifc-numeric-feedback-cases.json";

const directory=process.env.IFC_POC_TEST_DIR;
if (!directory) throw Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("invalid IFC numeric fields receive localized feedback without mutating STEP",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  let browser:Browser|undefined;
  try {
    browser=await chromium.launch();
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(5000);
    await page.goto(origin);
    const language=page.locator("#language");
    await language.selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    const source=(await makeRatioFixture()).replace("IFCRATIOMEASURE(12.5)","IFCINTEGER(12)")
      .replace("IFCPOSITIVERATIOMEASURE(2.5)","IFCPOSITIVELENGTHMEASURE(2.5)");
    await page.locator("#file").setInputFiles({name:"numeric-feedback.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(source)});
    await page.locator("#entity").selectOption("16");
    await page.locator("#inspect-properties").click();
    const selector=page.locator("#property-selector"),number=page.locator("#property-number"),apply=page.locator("#property-apply"),status=page.locator("#status");
    for(const row of vectors.cases.filter(row=>row.code!=="property.numeric-length")){
      await language.selectOption(row.lang);
      await selector.selectOption(row.id);
      await number.fill(row.input);
      await apply.click();
      await status.getByText(row.message,{exact:false}).waitFor({timeout:1800});
      expect(await page.locator("#undo").isDisabled()).toBe(true);
      await number.fill(row.before);
    }
    const lengthCase=vectors.cases.find(row=>row.code==="property.numeric-length")!;
    const paste=(input:string,start:number,end:number)=>number.evaluate((node,{input,start,end})=>{
      const field=node as HTMLInputElement;
      field.focus();
      field.setSelectionRange(start,end);
      const data=new DataTransfer();
      data.setData("text/plain",input);
      return field.dispatchEvent(new ClipboardEvent("paste",{bubbles:true,cancelable:true,clipboardData:data}));
    },{input,start,end});
    for(const row of vectors.paste){
      const before=row.before??lengthCase.before;
      await language.selectOption(row.lang);
      await selector.selectOption(row.id??lengthCase.id);
      await number.fill(before);
      expect(await paste(row.input,row.start,row.end)).toBe(row.allowed);
      if(row.message) await status.getByText(row.message,{exact:false}).waitFor({timeout:1800});
      expect(await number.inputValue()).toBe(before);
    }
    expect(await page.locator("#undo").isDisabled()).toBe(true);
    const download=page.waitForEvent("download");
    await page.locator("#export").click();
    expect(await readFile(await (await download).path())).toEqual(Buffer.from(source));
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
},60000);
