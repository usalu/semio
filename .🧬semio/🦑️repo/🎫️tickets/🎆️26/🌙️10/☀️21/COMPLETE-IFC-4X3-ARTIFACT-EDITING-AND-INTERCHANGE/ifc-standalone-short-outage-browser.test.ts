/** 🔌 Verifies a loaded standalone IFC can edit, paint, export, and save through a short network outage. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium,type Page} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

const directory=resolve(process.env.IFC_POC_TEST_DIR??resolve(import.meta.dirname,"🗑️generated/r309-ordinary"));
const manifest=process.env.IFC_POC_TEST_MANIFEST??"51caa93a41a81d24307cf7b78e50415bd777edde26da920962e872e1f28cc09a";
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
const download=async(page:Page)=>{
  const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
  return readFile(await file.path());
};
const exactFixtureEdit=(source:Buffer)=>{
  const marker="#55=IFCQUANTITYAREA('NetArea',$,$,25.749999999991743);";
  expect(source.toString().split(marker)).toHaveLength(2);
  return Buffer.from(source.toString().replace(marker,marker.replace("25.749999999991743","3.E1")));
};

test("a short network outage permits exact native editing and local draft save",async()=>{
  expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(manifest);
  const {origin,server}=await serveStaticSite(directory),browser=await chromium.launch();
  try{
    const original=await readFile(fixture),expected=exactFixtureEdit(original);
    const context=await browser.newContext({acceptDownloads:true}),page=await context.newPage();
    page.setDefaultTimeout(10000);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor();
    await page.locator("#file").setInputFiles(fixture);
    await page.locator("#entity-search:enabled").fill("44");
    await page.locator('#entity option[value="44"]').waitFor({state:"attached"});
    await page.locator("#entity").selectOption("44");
    await page.locator("#download-preview:enabled").waitFor();
    const raster=(tab:Page)=>tab.locator("#view").evaluate((canvas:HTMLCanvasElement)=>canvas.toDataURL());
    const before=await raster(page);

    const started=performance.now();
    await context.setOffline(true);
    await page.waitForFunction(()=>navigator.onLine===false);
    expect(await page.evaluate(async()=>fetch("/index.html",{cache:"no-store"}).then(()=>false,()=>true))).toBe(true);
    await page.locator("#inspect-properties").click();
    await page.locator('#property-selector option[value="o:57:56:55"]').waitFor({state:"attached"});
    await page.locator("#property-selector").selectOption("o:57:56:55");
    await page.locator("#earlier-property-check").click();
    await page.locator("#property-apply:enabled").waitFor();
    await page.locator("#property-number").fill("30");
    await page.locator("#property-apply").click();
    await page.locator("#undo:enabled").waitFor();
    expect(await download(page)).toEqual(expected);
    expect(await raster(page)).toBe(before);
    await page.locator("#draft-save").click();
    await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent?.includes("Local draft saved"));
    await Bun.sleep(Math.max(0,5_000-(performance.now()-started)));
    expect(await page.evaluate(()=>navigator.onLine)).toBe(false);
    await page.locator("#right").click();
    await page.waitForFunction((initial)=>{const rendered=document.querySelector<HTMLCanvasElement>("#view")?.toDataURL();return Boolean(rendered&&rendered!==initial);},before);
    const outageMs=performance.now()-started;
    expect(outageMs).toBeGreaterThanOrEqual(5_000);
    expect(outageMs).toBeLessThan(30_000);
    await context.setOffline(false);
    await page.waitForFunction(()=>navigator.onLine===true);
    expect(await page.evaluate(async()=>(await fetch("/index.html",{cache:"no-store"})).ok)).toBe(true);

    const restored=await context.newPage();
    await restored.goto(origin);
    await restored.locator("#language").selectOption("en");
    await restored.locator("#draft-resume").click();
    await restored.locator("#draft-documents").selectOption({index:0});
    await restored.locator("#draft-revisions").selectOption({index:0});
    await restored.locator("#draft-open").click();
    await restored.waitForFunction(()=>document.querySelector("#draft-status")?.textContent?.includes("Restored revision"));
    expect(await download(restored)).toEqual(expected);
    await restored.locator("#undo").click();
    await restored.locator("#redo:enabled").waitFor();
    expect(await download(restored)).toEqual(original);
    expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(manifest);
    console.log(JSON.stringify({manifest,browser:browser.version(),outageMs:Math.round(outageMs),exactNative:true,restoredDraft:true}));
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
