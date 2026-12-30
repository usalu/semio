/** 🧪 Check private straight disk inspection, native radius and exact source history. */
import { expect, test } from "bun:test";
import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import { diskRadiusFixture } from "./ifc-disk-radius-fixture.ts";
const directory = resolve(process.env.IFC_POC_TEST_DIR ?? resolve(import.meta.dirname, "🗑️generated/r295-auth"));
const { serveStaticSite, closeStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("private hollow disk radius changes one native value and is undoable", async () => {
  const { origin, server } = await serveStaticSite(directory), browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true }), source = diskRadiusFixture(true);
    page.setDefaultTimeout(5000); await page.goto(origin); await page.locator("#language").selectOption("en"); await page.locator("#editor").waitFor({ state: "visible" });
    await page.locator("#file").setInputFiles({ name: "synthetic-pipe.ifc", mimeType: "application/x-ifc", buffer: Buffer.from(source) });
    await page.locator("#entity-search:enabled").fill("1000"); await page.locator('#entity option[value="1000"]').waitFor({ state: "attached" }); await page.locator("#entity").selectOption("1000");
    await page.locator("#inspect-geometry").click(); await page.locator("#disk-radius-form").waitFor({ state: "visible" });
    expect(await page.locator("#disk-radius").inputValue()).toBe("500");
    const raster = async () => { await page.evaluate(() => new Promise<void>(r => requestAnimationFrame(() => requestAnimationFrame(() => r())))); return page.locator("#view").evaluate((c: HTMLCanvasElement) => c.toDataURL()); };
    const before = await raster();
    await page.locator("#disk-radius").fill("250"); await page.locator("#disk-radius-apply").click(); expect(await page.locator("#disk-radius").evaluate((e: HTMLInputElement) => e.validity.customError)).toBe(true); expect(await page.locator("#undo").isDisabled()).toBe(true);
    await page.locator("#disk-radius").fill("500.0"); await page.locator("#disk-radius-apply").click(); await page.waitForFunction(() => (document.querySelector("#disk-radius") as HTMLInputElement).value === "500"); expect(await page.locator("#undo").isDisabled()).toBe(true);
    await page.locator("#disk-radius").fill("700"); await page.locator("#inspect-geometry").click(); await page.locator("#inspect-geometry:enabled").waitFor(); expect(await page.locator("#disk-radius").inputValue()).toBe("700");
    await page.locator("#disk-radius").fill("700"); await page.locator("#disk-radius-apply").click(); await page.locator("#undo:enabled").waitFor();
    const download = async () => { const [file] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]); return await readFile((await file.path())!, "utf8"); };
    const edited = source.replace("IFCSWEPTDISKSOLID(#4012,500.,250.,$,$)", "IFCSWEPTDISKSOLID(#4012,700.,250.,$,$)");
    expect(await download()).toBe(edited); await writeFile(resolve(import.meta.dirname,"🗑️generated/disk-radius-browser.ifc"),edited); expect(await raster()).not.toBe(before); await page.locator("#undo").click(); await page.locator("#redo:enabled").waitFor(); expect(await download()).toBe(source); expect(await raster()).toBe(before);
    await page.locator("#redo").click(); await page.locator("#redo:disabled").waitFor(); expect(await download()).toBe(edited);
  } finally { await browser.close(); await closeStaticSite(server); }
}, 60000);
test("solid radius remains a protected draft through unrelated structural edits", async () => {
  const { origin, server } = await serveStaticSite(directory), browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads:true }), source = diskRadiusFixture(false); page.setDefaultTimeout(7500);
    await page.goto(origin); await page.locator("#language").selectOption("de"); await page.locator("#editor").waitFor({ state:"visible" });
    await page.locator("#file").setInputFiles({ name:"synthetic-bar.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(source) });
    await page.locator("#entity-search:enabled").fill("1000"); await page.locator('#entity option[value="1000"]').waitFor({ state:"attached" }); await page.locator("#entity").selectOption("1000");
    await page.locator("#inspect-geometry").click(); await page.locator("#disk-radius-form").waitFor({ state:"visible" }); expect(await page.locator("#disk-radius-label").textContent()).toContain("Außenradius");
    await page.locator("#disk-radius").fill("650"); await page.locator("#inspect-materials").click(); await page.locator("#create-material-assignment summary").click(); await page.locator("#material-create-name").fill("Steel"); await page.locator("#material-create-apply").click(); await page.locator("#material-rows button").first().waitFor({ state:"visible" }); expect(await page.locator("#disk-radius").inputValue()).toBe("650");
    await page.locator("#entity-search").fill("500"); await page.locator('#entity option[value="500"]').waitFor({state:"attached"}); await page.locator("#entity").selectOption("500"); await page.locator("#diagnostic-navigation-confirm").waitFor({state:"visible"}); await page.locator("#diagnostic-navigation-keep").click(); expect(await page.locator("#disk-radius").inputValue()).toBe("650"); expect(await page.locator("#entity").inputValue()).toBe("1000");
    await page.locator("#disk-radius-apply").click(); await page.locator("#undo:enabled").waitFor();
    const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]); expect(await readFile((await download.path())!,"utf8")).toContain("IFCSWEPTDISKSOLID(#4012,650.,$,$,$)");
  } finally { await browser.close(); await closeStaticSite(server); }
},60000);
test("shared mapped geometry never exposes the private radius editor", async () => {
  const { origin, server }=await serveStaticSite(directory), browser=await chromium.launch();
  try {
    const page=await browser.newPage({acceptDownloads:true}),source=diskRadiusFixture(false).replace("ENDSEC;\nEND-ISO-10303-21;","#999999=IFCREPRESENTATIONMAP(#1010,#1020);\nENDSEC;\nEND-ISO-10303-21;");page.setDefaultTimeout(7500);
    await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});await page.locator("#file").setInputFiles({name:"shared.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(source)});
    await page.locator("#entity-search:enabled").fill("1000");await page.locator('#entity option[value="1000"]').waitFor({state:"attached"});await page.locator("#entity").selectOption("1000");await page.locator("#inspect-geometry").click();await page.locator("#inspect-geometry:enabled").waitFor();expect(await page.locator("#disk-radius-form").isVisible()).toBe(false);
    const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);expect(await readFile((await download.path())!,"utf8")).toBe(source);
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
test("undoing radius after structural deletion rebuilds the preview without a cached proof", async () => {
  const { origin, server }=await serveStaticSite(directory), browser=await chromium.launch();
  try {
    const page=await browser.newPage({acceptDownloads:true}),source=diskRadiusFixture(true);page.setDefaultTimeout(7500);
    await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});await page.locator("#file").setInputFiles({name:"pipe.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(source)});
    await page.locator("#entity-search:enabled").fill("1000");await page.locator('#entity option[value="1000"]').waitFor({state:"attached"});await page.locator("#entity").selectOption("1000");
    const raster=async()=>{await page.evaluate(()=>new Promise<void>(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r()))));return page.locator("#view").evaluate((c:HTMLCanvasElement)=>c.toDataURL());},before=await raster();
    await page.locator("#inspect-geometry").click();await page.locator("#disk-radius-form").waitFor({state:"visible"});await page.locator("#disk-radius").fill("700");await page.locator("#disk-radius-apply").click();await page.locator("#undo:enabled").waitFor();
    await page.locator("#delete-occurrence summary").click();await page.locator("#delete-occurrence-apply").click();await page.locator("#undo:enabled").waitFor();await page.locator("#undo").click();await page.locator("#redo:enabled").waitFor();await page.locator("#undo").click();await page.locator("#undo:disabled").waitFor();
    const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);expect(await readFile((await download.path())!,"utf8")).toBe(source);expect(await raster()).toBe(before);
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
