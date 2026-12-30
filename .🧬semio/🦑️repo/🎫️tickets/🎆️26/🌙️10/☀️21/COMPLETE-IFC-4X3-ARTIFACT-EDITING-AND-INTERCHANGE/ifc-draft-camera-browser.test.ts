/** 🧭 Explicit local draft history retains the saved camera and original IFC bytes. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium,type Page} from "playwright";
import {restoreProbeDraft} from "./ifc-restore-probe-draft.ts";

const directory=resolve(process.env.IFC_POC_TEST_DIR!);
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

async function frame(page:Page){
  await page.waitForFunction(()=>document.querySelector("#frame-controls")?.hasAttribute("hidden"));
  const image=await page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>new Promise<string>(resolve=>{
    requestAnimationFrame(()=>requestAnimationFrame(()=>resolve(canvas.toDataURL())));
  }));
  return createHash("sha256").update(image).digest("hex");
}

test("saving a draft restores the saved viewport after reload",async()=>{
  const {origin,server}=await serveStaticSite(directory),browser=await chromium.launch();
  try{
    const page=await browser.newPage({viewport:{width:980,height:850},acceptDownloads:true});
    page.setDefaultTimeout(7500);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    await page.locator("#download-preview:enabled").waitFor();
    await page.locator("#view-direction").selectOption("top");
    await page.locator("#plus").press("Enter");
    await page.locator("#view").press("Shift+ArrowLeft");
    const saved=await frame(page);
    await page.locator("#draft-save").press("Enter");
    await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent==="Local draft saved");
    await page.locator("#view-direction").selectOption("front");
    expect(await frame(page)).not.toBe(saved);
    await page.reload();
    await page.locator("#language").selectOption("en");
    await restoreProbeDraft(page);
    await page.locator("#download-preview:enabled").waitFor();
    expect(await page.locator("#view-direction").inputValue()).toBe("top");
    expect(await frame(page)).toBe(saved);
    const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").press("Enter")]);
    expect(await readFile(await download.path())).toEqual(await readFile(resolve(directory,"wall.ifc")));
    expect(await page.locator("#undo").isDisabled()).toBe(true);
    await page.locator("#sample").click();
    await page.locator("#download-preview:enabled").waitFor();
    expect(await page.locator("#view-direction").inputValue()).toBe("orbit");
  }finally{await browser.close();await closeStaticSite(server);}
},60000);

test("IFC4 draft revisions reopen their own saved camera",async()=>{
  const {origin,server}=await serveStaticSite(directory),browser=await chromium.launch();
  try{
    const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📐️geometry/🧊️boolean/🧪️tests/official-bath.ifc");
    const page=await browser.newPage({viewport:{width:980,height:850},acceptDownloads:true});
    page.setDefaultTimeout(7500);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#file:visible").setInputFiles(fixture);
    const save=async()=>{
      await page.locator("#draft-save:enabled").press("Enter");
      await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent==="Local draft saved");
    };
    const direction=page.locator("#view-direction");
    await direction.selectOption("front");
    const front=await frame(page);
    await save();
    await direction.selectOption("side");
    const side=await frame(page);
    expect(side).not.toBe(front);
    await save();
    await page.reload();
    await page.locator("#language").selectOption("en");
    await restoreProbeDraft(page);
    expect(await direction.inputValue()).toBe("side");
    expect(await frame(page)).toBe(side);
    await page.locator("#draft-resume").press("Enter");
    await page.locator("#draft-documents option").first().waitFor({state:"attached"});
    await page.locator("#draft-documents").selectOption({index:0});
    await page.locator('#draft-revisions option[value="1"]').waitFor({state:"attached"});
    await page.locator("#draft-revisions").selectOption("1");
    await page.locator("#draft-open").press("Enter");
    const confirmation=page.locator("#draft-replace-accept");
    if(await confirmation.isVisible())await confirmation.press("Enter");
    await page.waitForFunction(()=>document.querySelector("#view-direction")?.value==="front");
    expect(await frame(page)).toBe(front);
    const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").press("Enter")]);
    expect(await readFile(await download.path())).toEqual(await readFile(fixture));
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
