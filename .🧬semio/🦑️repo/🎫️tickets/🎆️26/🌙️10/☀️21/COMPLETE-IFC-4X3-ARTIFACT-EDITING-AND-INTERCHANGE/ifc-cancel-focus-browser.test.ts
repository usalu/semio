/** ⌨️ Verifies focus after cancelling an in-progress native IFC load. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import input from "./ifc-landscape-preview-cancel-cases.json";

const directory=process.env.IFC_POC_TEST_DIR;
if(!directory)throw Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);

test("native keyboard cancellation restores file input focus and respects a later focus move",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory)),browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption(input.previous.product);
    const file=page.locator("#file"),status=page.locator("#status"),cancel=page.locator("#cancel");
    const focus=()=>page.evaluate(()=>document.activeElement?.id||document.activeElement?.tagName);
    const save=async()=>{
      const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
      return readFile(await download.path());
    };
    const original=await save();
    const start=async()=>{
      await file.focus();
      const checkpoint=status.getByText(input.phase,{exact:false}).waitFor();
      await file.setInputFiles(resolve(input.file));
      await checkpoint;
    };
    await start();
    await cancel.focus();
    expect(await focus()).toBe("cancel");
    await page.keyboard.press("Enter");
    await status.getByText(input.cancelled,{exact:true}).waitFor();
    expect(await focus()).toBe("file");
    expect(await page.locator("#entity").inputValue()).toBe(input.previous.product);
    await start();
    await page.locator("#language").focus();
    await cancel.evaluate((button:HTMLButtonElement)=>button.click());
    await status.getByText(input.cancelled,{exact:true}).waitFor();
    expect(await focus()).toBe("language");
    expect(await save()).toEqual(original);
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
