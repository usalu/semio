/** 📋 Native property creation keeps unrepresentable numeric paste text out of IFC history. */
import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import vectors from "./ifc-numeric-author-paste-cases.json";

const directory=process.env.IFC_POC_TEST_DIR;
if(!directory) throw Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("numeric authoring refuses silent paste normalization and preserves IFC bytes",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(5000);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption("16");
    await page.locator("#create-property summary").click();
    const type=page.locator("#create-property-type"), field=page.locator("#create-property-value");
    const save=async()=>{
      const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
      return readFile(await download.path());
    };
    const source=await save();
    for(const row of vectors.cases){
      await page.locator("#language").selectOption(row.lang);
      await type.selectOption(row.type);
      await field.fill(row.before);
      const accepted=await field.evaluate((input:HTMLInputElement,{input:data,start,end})=>{
        input.focus();
        input.setSelectionRange(start,end);
        const transfer=new DataTransfer();
        transfer.setData("text/plain",data);
        return input.dispatchEvent(new ClipboardEvent("paste",{bubbles:true,cancelable:true,clipboardData:transfer}));
      },row);
      expect(accepted).toBe(!row.message);
      if(row.message) await page.locator("#status").getByText(row.message,{exact:false}).waitFor({timeout:1500});
      expect(await field.inputValue()).toBe(row.before);
    }
    expect(await page.locator("#undo").isDisabled()).toBe(true);
    expect(await save()).toEqual(source);
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
