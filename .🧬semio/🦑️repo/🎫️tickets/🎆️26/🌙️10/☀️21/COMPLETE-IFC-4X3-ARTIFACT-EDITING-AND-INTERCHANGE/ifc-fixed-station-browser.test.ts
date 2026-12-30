/** 🎢 Exercises private station authoring on the unchanged official curved IFC4.3 fixture. */
import {expect,test} from "bun:test";
import {createRequire} from "node:module";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {restoreProbeDraft} from "./ifc-restore-probe-draft.ts";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import fixture from "./ifc-fixed-station-cases.json";

const dir=resolve(process.env.IFC_POC_TEST_DIR??resolve(import.meta.dirname,"🗑️generated/fixed-station-a"));
const framework=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(framework).href);

test("official curved section edits native stations, preserves exact bytes and rejects excess curvature span",async()=>{
  const {origin,server}=await serveStaticSite(dir),browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true}),errors:string[]=[];
    page.setDefaultTimeout(7500);
    page.on("pageerror",error=>errors.push(String(error)));
    const file=resolve(root,"🧪️fixtures/official",fixture.file),original=await readFile(file,"utf8");
    const edited=original.replace("IFCLENGTHMEASURE(300.), IFCLENGTHMEASURE(600.), #121","IFCLENGTHMEASURE(325.), IFCLENGTHMEASURE(575.), #121");
    await page.goto(origin);
    await page.locator("#language").selectOption("de");
    await page.locator("#editor").waitFor();
    await page.locator("#file").setInputFiles(file);
    await page.locator("#entity-search:enabled").fill(fixture.product);
    await page.locator('#entity option[value="107"]').waitFor({state:"attached"});
    await page.locator("#entity").selectOption(fixture.product);
    await page.locator("#inspect-geometry:enabled").click();
    await page.locator("#station-form").waitFor();
    const start=page.locator("#station-start"),end=page.locator("#station-end");
    expect([await start.inputValue(),await end.inputValue()]).toEqual(["300","600"]);
    expect(Number(await end.getAttribute("max"))).toBeCloseTo(fixture.curveLength,10);
    const raster=async()=>{
      await page.evaluate(()=>new Promise<void>(ok=>requestAnimationFrame(()=>requestAnimationFrame(()=>ok()))));
      await page.locator("#frame-controls").waitFor({state:"hidden"});
      return page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>canvas.toDataURL());
    };
    const before=await raster();
    await start.fill("0");await end.fill("900");
    await page.locator("#station-apply").click();
    expect(await end.evaluate((input:HTMLInputElement)=>input.validationMessage)).toContain("Krümmung");
    expect(await page.locator("#undo").isDisabled()).toBe(true);
    await start.fill("325");await end.fill("575");
    await page.locator("#language").selectOption("en");
    await page.locator("#station-apply").click();
    await page.locator("#undo:enabled").waitFor();
    const after=await raster();
    expect(after).not.toBe(before);
    const exported=async()=>{
      const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
      return readFile(await download.path(),"utf8");
    };
    const bytes=await exported();
    expect(bytes).toBe(edited);
    const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
    const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
    const api=new web.IfcAPI();
    await api.Init();
    const model=api.OpenModel(new TextEncoder().encode(bytes));
    try{
      const row=api.GetLine(model,Number(fixture.item));expect([row.StartParam.value,row.EndParam.value]).toEqual(fixture.after);
      expect(api.GetFlatMesh(model,Number(fixture.product)).geometries.size()).toBe(1);
    }finally{api.CloseModel(model);api.Dispose();}
    await page.locator("#undo").click();
    await page.locator("#redo:enabled").waitFor();
    expect(await exported()).toBe(original);
    expect(await raster()).toBe(before);
    await page.locator("#redo").click();
    await page.locator("#undo:enabled").waitFor();
    expect(await exported()).toBe(edited);
    expect(await raster()).toBe(after);
    await page.locator("#draft-save").click();await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent==="Local draft saved");
    page.once("dialog",dialog=>dialog.accept());await page.reload();await page.locator("#language").selectOption("en");await restoreProbeDraft(page);
    expect(await exported()).toBe(edited);await page.locator("#undo:enabled").click();await page.locator("#redo:enabled").waitFor();expect(await exported()).toBe(original);await page.locator("#redo:enabled").click();await page.locator("#undo:enabled").waitFor();expect(await exported()).toBe(edited);
    expect(errors).toEqual([]);
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
