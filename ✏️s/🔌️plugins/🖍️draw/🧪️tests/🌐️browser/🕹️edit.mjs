/** 🕹️ Imports vector grids, nudges a selected layer and checks independent PDF pixels across undo. */
import assert from "node:assert/strict";
import {mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {chromium} from "playwright";
import {createCanvas,loadImage} from "@napi-rs/canvas";
import {openCommandForm,openCommandRow} from "./🎛️commands.mjs";
import {assertPdfDifference,assertPdfPainting} from "./🔮️oracle.mjs";
import {editWorkload} from "./🕹️edit-fixture.mjs";
import {filledInterior} from "./🎯️pick.mjs";
import {uploadSvgAndWaitForTree} from "./🌳️imported-svg.mjs";

const root=dirname(fileURLToPath(import.meta.url)),fixture=JSON.parse(readFileSync(join(root,"🕹️edit.json"),"utf8")),journey=JSON.parse(readFileSync(join(root,"🔣️.json"),"utf8")),args=process.argv.slice(2);
const flag=name=>{const index=args.indexOf(name);assert(index>=0&&args[index+1]&&!args[index+1].startsWith("--"),`${name} required`);return args[index+1];};
const url=new URL(flag("--serve")),locale=flag("--locale"),output=resolve(flag("--output"));assert(journey.locales.includes(locale));url.searchParams.set("plugin","draw");mkdirSync(output,{recursive:true});
const requestedCount = args.includes("--shape-count") ? Number(flag("--shape-count")) : undefined;
const cases = requestedCount === undefined ? fixture.counts : fixture.counts.filter(({columns,rows}) => columns*rows === requestedCount);
assert(cases.length, "The requested shape count must appear in the fixture");
const browser=await chromium.launch({headless:true,args:["--use-angle=swiftshader","--enable-unsafe-swiftshader","--enable-unsafe-webgpu"]}),report={url:url.href,locale,cases:[],errors:[]};
const save=()=>writeFileSync(join(output,"edit-report.json"),JSON.stringify(report,null,2));
const runCase = async dimensions => {
 const context=await browser.newContext({locale,viewport:{width:1600,height:1000},acceptDownloads:true}),page=await context.newPage();
 const firstError = report.errors.length;
 try {
 await page.routeWebSocket(address=>address.host===url.host&&address.searchParams.has("token"),()=>undefined);
 page.on("pageerror",error=>report.errors.push(String(error)));
 page.on("console",message=>{if(message.type()==="error"||message.type()==="warning"&&message.text().includes("refused: dispatch-failed"))report.errors.push(message.text());});
 await page.goto(url.href,{waitUntil:"domcontentloaded",timeout:60000});
 await page.waitForFunction(()=>document.documentElement.dataset.semioOsReady||document.documentElement.dataset.semioOsError,undefined,{timeout:90000});
 assert.equal(await page.evaluate(()=>document.documentElement.dataset.semioOsReady),journey.ready);
 const surface=page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"]').first();await surface.waitFor({state:"visible",timeout:30000});
 const canvas=surface.locator("canvas").first();await canvas.waitFor({state:"visible",timeout:30000});
 const status=page.locator('[id="drawing-composite"] [data-slot="engagement-status"]'),engagement=page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first();
 const showStatus=async()=>{if(!await status.isVisible())await engagement.click({timeout:15000});await status.waitFor({state:"visible",timeout:15000});};
 const waitCount=async(count,selected)=>{await showStatus();await page.waitForFunction(({count,selected})=>{const text=document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent??"",match=text.match(/(\d+) (?:layers?|Ebenen?) · (\d+) (?:selected|ausgewählt)/);return !!match&&Number(match[1])===count&&(selected===undefined||Number(match[2])===selected);},{count,selected},{timeout:120000});};
 const exportPdf = async name => {
  await showStatus();
  const form = await openCommandForm(page, journey.exportCommand);
  await form.arg("format").click({timeout:15000});
  await page.getByRole("option",{name:"PDF",exact:true}).click({timeout:15000});
  const beganOnPage = await page.evaluate(() => { localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS_HOP_TRACE", "1"); globalThis.dispatchEvent(new Event("semio-runtime-diagnostics-changed")); return performance.now(); });
  const started = performance.now(), timing = { name };
  (report.pdfExports ??= []).push(timing);
  try {
   const [download] = await Promise.all([
    page.waitForEvent("download",{timeout:120000}),
    form.execute.click({timeout:15000}).then(() => { timing.clickMs = Math.round(performance.now()-started); }),
   ]);
   timing.downloadMs = Math.round(performance.now()-started);
   const path = join(output,name);
   await download.saveAs(path);
   assert.equal(await download.failure(),null);
   const pixels = await assertPdfPainting(readFileSync(path),fixture.pages);
   timing.verifiedMs = Math.round(performance.now()-started);
   return pixels;
  } finally {
   timing.trace = await page.evaluate(since => {
    const totals = {};
    for (const {name, startTime, duration, detail} of performance.getEntriesByType("measure")) {
     if (!name.startsWith("semio.") || startTime < since) continue;
     if (typeof detail?.actorId === "string" && !detail.actorId.startsWith("draw#")) continue;
     const row = totals[name] ??= {count:0, firstMs:Math.round(startTime-since), peakMs:0};
     row.count++;
     row.lastMs = Math.max(row.lastMs ?? 0, Math.round(startTime+duration-since));
     row.peakMs = Math.max(row.peakMs, Math.round(duration));
     if (detail) row.lastDetail = detail;
    }
    const notices = [...document.querySelectorAll('[data-notice-code], [role="alert"], [role="progressbar"]')].slice(0,20)
     .map(node => ({code:node.getAttribute("data-notice-code"), value:node.getAttribute("aria-valuenow"), text:node.textContent?.trim().slice(0,300)}));
    return {elapsedMs:Math.round(performance.now()-since), totals, notices};
   }, beganOnPage).catch(() => null);
   save();
  }
 };
 const selectDirect=async()=>{const unfold=page.locator('[id^="framework.window."][id$=".utilityBar.unfold"]').first();if(await unfold.isVisible().catch(()=>false))await unfold.click({timeout:15000});const button=page.locator('[id="selectDirect"]').first(),group=page.locator('[id^="ui.utilities."][id$=".group.group:Select"]').first(),opened=!await button.isVisible().catch(()=>false);if(opened)await group.click({timeout:15000});await button.waitFor({state:"visible",timeout:15000});if(await button.getAttribute("aria-pressed")!=="true")await button.click({timeout:15000});await page.waitForFunction(()=>document.getElementById("selectDirect")?.getAttribute("aria-pressed")==="true",undefined,{timeout:15000});if(opened&&await button.isVisible())await group.click({timeout:15000});};
 const pickFilled=async()=>{
  if(await status.isVisible())await engagement.click({timeout:15000});
  const deadline=Date.now()+30000;let point,box,bitmap;
  do{box=await canvas.boundingBox();assert(box&&box.width>0&&box.height>0,"Visible canvas bounds required");bitmap=await loadImage(await canvas.screenshot({timeout:10000}));const scale=await page.evaluate(()=>devicePixelRatio);assert(Math.abs(bitmap.width-box.width*scale)<2&&Math.abs(bitmap.height-box.height*scale)<2,"Canvas screenshot must cover its CSS bounds without clipping");const image=createCanvas(bitmap.width,bitmap.height),context=image.getContext("2d");context.drawImage(bitmap,0,0);point=filledInterior(context.getImageData(0,0,bitmap.width,bitmap.height).data,bitmap.width,bitmap.height,fixture.fill,fixture.tolerance,fixture.radius);if(!point)await new Promise(resolve=>setTimeout(resolve,250));}while(!point&&Date.now()<deadline);
  assert(point,"No solid imported fill interior visible on the Draw canvas");const x=box.x+(point.x+0.5)*box.width/bitmap.width,y=box.y+(point.y+0.5)*box.height/bitmap.height;
  assert(await canvas.evaluate((element,{x,y})=>document.elementFromPoint(x,y)===element,{x,y}),"The chosen canvas point is obscured");await page.mouse.click(x,y);return {pixel:point,css:{x,y},bitmap:{width:bitmap.width,height:bitmap.height}};
 };
  const workload=editWorkload(dimensions,fixture.spacing),row=await openCommandRow(page,{...journey.exportCommand,command:"importDocument"});
  const [chooser]=await Promise.all([page.waitForEvent("filechooser",{timeout:30000}),row.click({timeout:15000})]);
  const {child:layer}=await uploadSvgAndWaitForTree(page,chooser,{name:`edit-${workload.count}.svg`,mimeType:"image/svg+xml",buffer:Buffer.from(workload.svg)},workload.count,observation=>{
   (report.importIntake??=[]).push(observation);
   save();
  });
  await waitCount(1,0);await selectDirect();const pick=await pickFilled();await waitCount(1,1);
  await layer.waitFor({state:"visible",timeout:30000});const selectedId=await layer.getAttribute("id");assert(selectedId);await layer.click({timeout:15000});await waitCount(1,1);
  const before=await exportPdf(`edit-${workload.count}-before.pdf`);assert.deepEqual([before.width,before.height],[workload.width,workload.height]);
  await surface.focus();const start=performance.now();await page.keyboard.press(fixture.nudge);const edited=await exportPdf(`edit-${workload.count}-after.pdf`);const editAndExportMs=Math.round(performance.now()-start),difference=assertPdfDifference(before,edited);
  await surface.focus();const undoStart=performance.now();await page.keyboard.press(`${process.platform==="darwin"?"Meta":"Control"}+${fixture.undo}`);const restored=await exportPdf(`edit-${workload.count}-undo.pdf`);const undoAndExportMs=Math.round(performance.now()-undoStart);
  assert.deepEqual([restored.width,restored.height,restored.digest],[before.width,before.height,before.digest],"Undo must restore the exact independently rendered PDF pixels");
  assert.deepEqual(report.errors.slice(firstError), [], report.errors.slice(firstError).join("\n"));
  report.cases.push({count:workload.count,pick,selectedId,editAndExportMs,undoAndExportMs,difference,restored:restored.digest});save();console.log(`[draw-edit] ${workload.count} layers verified`);
 } catch (error) {
  await page.screenshot({path:join(output,`failure-${dimensions.columns*dimensions.rows}.png`)}).catch(()=>undefined);
  throw error;
 } finally { await context.close(); }
};
try{
 const failures = [];
 for (const dimensions of cases) {
  try { await runCase(dimensions); }
  catch (error) {
   failures.push({count:dimensions.columns*dimensions.rows, error:String(error)});
   report.caseFailures=failures;
   save();
  }
 }
 assert.deepEqual(failures, [], "Every requested scale must pass");
}catch(error){report.failure=String(error);throw error;}finally{save();await browser.close();}
