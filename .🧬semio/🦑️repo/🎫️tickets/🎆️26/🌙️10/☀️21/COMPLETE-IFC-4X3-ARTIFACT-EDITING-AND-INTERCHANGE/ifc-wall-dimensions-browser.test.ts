/** 📏 Exercises completed-frame wall dimensions, history and opening protection. */
import {expect,test} from "bun:test";
import {readFile,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium,type Locator} from "playwright";
import { wallDimensionsSeed } from "./ifc-wall-dimensions-seed.ts";
const directory=resolve(process.env.IFC_POC_TEST_DIR??join(import.meta.dirname,"🗑️generated/ifc-prototype")),capture=resolve(process.env.IFC_CAPTURE_DIR??join(import.meta.dirname,"🗑️generated"));
const {closeStaticSite,serveStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
async function frame(view:Locator){return view.evaluate((canvas:HTMLCanvasElement)=>{const pixels=canvas.getContext("2d")!.getImageData(0,0,canvas.width,canvas.height).data;let count=0;for(let i=3;i<pixels.length;i+=4)if(pixels[i]!>=128)count++;return {data:canvas.toDataURL(),count};});}
async function painted(view:Locator,previous?:string){const until=Date.now()+15000;do{const image=await frame(view);if(image.count>100&&(!previous||image.data!==previous))return image;await new Promise(r=>setTimeout(r,30));}while(Date.now()<until);throw Error("Expected completed wall frame");}
test("two localized wall dimension edits paint and undo separately",async()=>{const {server,origin}=await serveStaticSite(directory),browser=await chromium.launch();try{
 const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(7500);const before=process.env.IFC_WALL_DIMENSIONS_INPUT ? await readFile(process.env.IFC_WALL_DIMENSIONS_INPUT) : await wallDimensionsSeed(),save=async()=>{const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);return readFile((await download.path())!);};
 await page.goto(origin);await page.locator("#language").selectOption("en");await page.waitForFunction(()=>typeof document.querySelector<HTMLInputElement>("#file")?.onchange==="function");await page.locator("#file").setInputFiles({name:"wall.ifc",mimeType:"application/x-ifc",buffer:before});await page.locator("#document-filename").getByText("wall.ifc",{exact:true}).waitFor();await page.locator("#entity").selectOption("21");const view=page.locator("#view"),initial=await painted(view);await page.locator("#inspect-geometry").click();await page.locator("#beam-section-fields").waitFor();
 expect(await page.getByLabel("Length (model units)",{exact:true}).inputValue()).toBe("4");expect(await page.getByLabel("Thickness (model units)",{exact:true}).inputValue()).toBe("0.2");expect(await page.getByLabel("Height (model units)",{exact:true}).inputValue()).toBe("3");await page.getByLabel("Length (model units)",{exact:true}).fill("5");await page.getByLabel("Thickness (model units)",{exact:true}).fill("0.3");await page.getByLabel("Height (model units)",{exact:true}).fill("4");await page.locator("#language").selectOption("de");expect(await page.getByLabel("Länge (Modelleinheiten)",{exact:true}).inputValue()).toBe("5");expect(await page.getByLabel("Dicke (Modelleinheiten)",{exact:true}).inputValue()).toBe("0.3");expect(await page.getByLabel("Höhe (Modelleinheiten)",{exact:true}).inputValue()).toBe("4");await page.getByRole("button",{name:"Abmessungen übernehmen",exact:true}).click();const first=await save(),firstFrame=await painted(view,initial.data);expect(first).not.toEqual(before);
 await page.locator("#inspect-geometry").click();await page.locator("#beam-section-fields").waitFor();await page.getByLabel("Länge (Modelleinheiten)",{exact:true}).fill("6");await page.getByLabel("Dicke (Modelleinheiten)",{exact:true}).fill("0.4");await page.getByLabel("Höhe (Modelleinheiten)",{exact:true}).fill("5");await page.getByRole("button",{name:"Abmessungen übernehmen",exact:true}).click();const second=await save();await painted(view,firstFrame.data);expect(second).not.toEqual(first);
 await page.locator("#undo").click();expect(await save()).toEqual(first);await page.locator("#undo").click();expect(await save()).toEqual(before);await page.locator("#redo").click();expect(await save()).toEqual(first);await page.locator("#redo").click();expect(await save()).toEqual(second);await writeFile(join(capture,"ifc-wall-dimensions-browser-before.ifc"),before);await writeFile(join(capture,"ifc-wall-dimensions-browser.ifc"),first);
 }finally{await browser.close();await closeStaticSite(server);}},45000);
test("real wall opening does not receive wall dimension authority",async()=>{const {server,origin}=await serveStaticSite(directory),browser=await chromium.launch();try{
 const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(7500);const before=await readFile(process.env.IFC_WALL_DIMENSIONS_OPENING_INPUT??join(import.meta.dirname,"ifc-wall-opening-authored.ifc")),save=async()=>{const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);return readFile((await download.path())!);};await page.goto(origin);await page.locator("#language").selectOption("en");await page.waitForFunction(()=>typeof document.querySelector<HTMLInputElement>("#file")?.onchange==="function");await page.locator("#file").setInputFiles({name:"opening.ifc",mimeType:"application/x-ifc",buffer:before});await page.locator("#document-filename").getByText("opening.ifc",{exact:true}).waitFor();await page.locator("#entity").selectOption("21");await painted(page.locator("#view"));await page.locator("#inspect-geometry").click();await page.waitForFunction(()=>{const e=document.querySelector<HTMLButtonElement>("#inspect-geometry");return !!e&&!e.disabled;});expect(await page.locator("#beam-section-fields").isHidden()).toBe(true);expect(await page.locator("#undo").isDisabled()).toBe(true);expect(await save()).toEqual(before);
 }finally{await browser.close();await closeStaticSite(server);}},35000);

test("cancelling wall dimensions preserves the IFC and leaves a usable editor", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    const input = process.env.IFC_WALL_DIMENSIONS_INPUT
      ? await readFile(process.env.IFC_WALL_DIMENSIONS_INPUT)
      : await wallDimensionsSeed();
    const save = async () => {
      const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await download.path())!);
    };
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.waitForFunction(() => typeof document.querySelector<HTMLInputElement>("#file")?.onchange === "function");
    await page.locator("#file").setInputFiles({ name: "wall-cancel.ifc", mimeType: "application/x-ifc", buffer: input });
    await page.locator("#document-filename").getByText("wall-cancel.ifc", { exact: true }).waitFor();
    await page.locator("#entity").selectOption("21");
    const view = page.locator("#view");
    await page.locator("#inspect-geometry").click();
    await page.locator("#beam-section-fields").waitFor();
    await view.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
    const initial = await painted(view);
    await page.getByLabel("Length (model units)", {exact:true}).fill("5");
    await page.evaluate(() => {
      document.querySelector<HTMLButtonElement>("#extrusion-apply")!.click();
      const cancel = document.querySelector<HTMLButtonElement>("#cancel")!;
      if (cancel.hidden || cancel.disabled || !cancel.getClientRects().length) throw new Error("Edit cancellation was unavailable");
      cancel.click();
    });
    await page.waitForFunction(() => document.getElementById("status")?.textContent === "Cancelled");
    expect(await page.locator("#undo").isDisabled()).toBe(true);
    expect(await save()).toEqual(input);
    expect((await frame(view)).data).toEqual(initial.data);
    await page.locator("#extrusion-apply").click();
    await painted(view, initial.data);
    expect(await save()).not.toEqual(input);
    await page.locator("#undo").click();
    expect(await save()).toEqual(input);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 45000);
