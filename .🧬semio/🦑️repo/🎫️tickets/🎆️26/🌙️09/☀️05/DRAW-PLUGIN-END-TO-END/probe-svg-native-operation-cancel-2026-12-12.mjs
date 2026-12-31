/** 🛑 Observes an ordinary Draw SVG export and uses its native operation cancellation control. */
import assert from "node:assert/strict";
import {mkdirSync,writeFileSync} from "node:fs";
import {createRequire} from "node:module";
import {resolve,join} from "node:path";
import {openCommandForm} from "./command-panel-28.mjs";
import {largeRaster} from "./large-raster-browser.mjs";
import {preflightPagesPinV1,navigatePagesReleaseV1} from "./pages-smoke-pin-dec30.mjs";
import {readDocumentExportBandsV1} from "./draw-export-band.mjs";
const root=resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser"),require=createRequire(join(root,"🟦️.mjs"));
const {repoCacheDirectory}=require(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts"));
process.env.PLAYWRIGHT_BROWSERS_PATH??=repoCacheDirectory(process.cwd(),"tools","ms-playwright");
const {chromium}=require("playwright");
const [origin,output,expectedWasm,locale,releaseVersion,manifestSha256]=process.argv.slice(2);
assert(origin && output && ["en","de"].includes(locale) && [expectedWasm,releaseVersion,manifestSha256].every(value=>/^[a-f0-9]{64}$/u.test(value??"")), "Expected origin, output, component SHA-256, locale, release version and manifest SHA-256");
const url=new URL(origin),out=resolve(output);
assert(url.pathname.endsWith("/"));
url.searchParams.set("plugin","draw");
url.searchParams.set("lang",locale);
mkdirSync(out,{recursive:true});
const report={url:url.href,releaseVersion,manifestSha256,observations:[],downloads:[],errors:[],outcome:"incomplete"};
const save=()=>writeFileSync(join(out,"report.json"),JSON.stringify(report,null,2));
const receiptUrl=new URL("🔌️plugin-modules/🖍️draw/🧾️receipt.json".split("/").map(encodeURIComponent).join("/"),url);
const checkPin=async()=>{
 const pin=await preflightPagesPinV1(url.href,releaseVersion,fetch,{manifestSha256});
 const response=await fetch(receiptUrl,{cache:"no-store",redirect:"error",signal:AbortSignal.timeout(15000)});
 assert(response.ok,"Could not read the Draw component receipt");
 report.receipt=(await response.json()).wasmSha256;
 assert.equal(report.receipt,expectedWasm,"Draw component changed");
 return pin;
};
const pin=await checkPin();
const browser=await chromium.launch({headless:true,args:["--use-angle=swiftshader","--enable-unsafe-swiftshader","--enable-unsafe-webgpu"]});
let page;
try{
 page=await browser.newPage({locale,viewport:{width:1600,height:1000},acceptDownloads:true,serviceWorkers:"block"});page.on("download",d=>{report.downloads.push({at:Date.now(),name:d.suggestedFilename()});save();});page.on("pageerror",e=>report.errors.push(String(e)));
 await page.routeWebSocket(address=>address.host===url.host&&address.searchParams.has("token"),()=>undefined);
 await navigatePagesReleaseV1(page,url.href,pin,"draw-export-cancellation");await page.waitForFunction(()=>document.documentElement.dataset.semioOsReady||document.documentElement.dataset.semioOsError,undefined,{timeout:90000});assert.equal(await page.evaluate(()=>document.documentElement.dataset.semioOsReady),"draw");
 const status=page.locator("[id=\"drawing-composite\"] [data-slot=\"engagement-status\"]");const show=async()=>{if(!await status.isVisible().catch(()=>false))await page.locator("[id^=\"framework.window.\"][id$=\".engagement.toggle\"]").first().click({timeout:15000});};const layers=async()=>{const text=await status.textContent().catch(()=>"");return Number(text?.match(/(\d+) (?:layers?|Ebenen?) ·/)?.[1]??-1);};await show();
 await page.locator("[id=\"playground.navbar.fixture\"]").click();await page.getByRole("option",{name:locale==="de"?"Leere Zeichnung":"Blank Drawing",exact:true}).click();await show();
 await page.waitForFunction(()=>/^0 (?:layers?|Ebenen?) ·/.test(document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent?.trim()??""),undefined,{timeout:60000});
 const raster=await largeRaster("png",384);report.fixture={bytes:raster.buffer.length,width:raster.raster.width,height:raster.raster.height};const add=await openCommandForm(page,"addLayer");await add.arg("kind").click();await page.getByRole("option",{name:locale==="de"?"Bild":"Image",exact:true}).click();const chooser=page.waitForEvent("filechooser",{timeout:30000});await add.execute.click();await (await chooser).setFiles({name:raster.name,mimeType:raster.mimeType,buffer:raster.buffer});
 const limit=Date.now()+100000;while(Date.now()<limit&&await layers()!==1)await page.waitForTimeout(250);report.importedLayers=await layers();assert.equal(report.importedLayers,1,"image layer not admitted");
 const form=await openCommandForm(page,"exportDocument");await form.arg("format").click();await page.getByRole("option",{name:"SVG",exact:true}).click();

 const running = () => page.evaluate(readDocumentExportBandsV1);
 const prior = new Set((await running()).map(row => row.id));
 const localCancel = locale === "de" ? "Abbrechen" : "Cancel";
 report.exportStarted = Date.now();
 await form.execute.click({ timeout: 15000 });
 const deadline = Date.now() + 30000;
 let owner;
 let initial;
 while (Date.now() < deadline && report.downloads.length === 0) {
   const matching = (await running()).filter(row => !prior.has(row.id));
   assert(matching.length < 2, "Two new matching export owners");
   if (matching.length) {
     const next = matching[0];
     report.observations.push(next);
     initial ??= next;
     assert.equal(next.id, initial.id, "Running task was replaced before cancellation");
     if (next.enabled && ((next.progress !== null && next.progress !== initial.progress) || next.status !== initial.status || next.progressText !== initial.progressText)) {
       owner = next;
       break;
     }
   }
   await page.waitForTimeout(200);
 }
 assert(owner, "No unique native export control with changing progress");
 report.owner = owner;
 const button = page.getByRole("button", { name: localCancel, exact: true }).and(page.locator('[id="' + owner.id + '"]'));
 assert.equal(await button.count(), 1);
 await button.click({ timeout: 5000 });
 report.cancelAt = Date.now();
 await page.locator('[id="' + owner.id + '"]').waitFor({ state: "detached", timeout: 30000 });
 report.retiredAt = Date.now();
 assert.equal(report.downloads.length, 0, "Cancelled export downloaded before terminal removal");
 await show();
 assert.equal(await layers(), 1, "Cancellation disturbed the drawing");
 const create = await openCommandForm(page, "addLayer");
 await create.arg("kind").click();
 await page.getByRole("option", { name: locale === "de" ? "Rechteck" : "Rectangle", exact: true }).click({ timeout: 10000 });
 await create.execute.click({ timeout: 10000 });
 const editLimit = Date.now() + 10000;
 while (Date.now() < editLimit && await layers() !== 2) await page.waitForTimeout(150);
 assert.equal(await layers(), 2, "A new shape did not publish after export cancellation");
 report.responsiveLayers = 2;
 const positiveBound = Number(process.env.DRAW_EXPORT_CANCEL_FOLLOWUP_MS ?? 170000);
 assert(Number.isSafeInteger(positiveBound) && positiveBound >= 10000);
 const elapsed = Math.max(10000, report.exportStarted + positiveBound - Date.now());
 const late = await page.waitForEvent("download", { timeout: elapsed }).catch(error => {
   if (error.name !== "TimeoutError") throw error;
   return null;
 });
 assert.equal(late, null, "Cancelled export delivered a late download");
 assert.equal(report.downloads.length, 0);
 assert.equal(report.errors.length, 0);
 await checkPin();
 report.outcome = "cancelled-exact-operation";
 await page.screenshot({ path: join(out, "state.png") });
} catch(error) {
 report.failure = String(error);
 report.outcome = "failed";
 await page?.screenshot({ path: join(out, "state.png") }).catch(() => undefined);
 throw error;
} finally {
 save();
 await browser.close();
}
