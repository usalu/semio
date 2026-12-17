import assert from "node:assert/strict";
import { chromium } from "playwright";
import { dismissIntroduction, seatLocale } from "@semio-tech/framework-os-dev/testing/program-matrix";

const address=process.argv[2];
if(process.argv.includes("--check")){console.log("[GERMAN INITIAL CANCEL] syntax verified");process.exit(0);}
assert(address,"Pass the React server URL");
const browser=await chromium.launch({headless:false,args:["--enable-unsafe-webgpu","--ignore-gpu-blocklist"]});
const page=await (await browser.newContext({viewport:{width:1600,height:1050},locale:"de-DE"})).newPage();
const composite='[data-surface-id$=":raster-composite"]';
const checkpoint=async(label:string)=>console.log("[GERMAN CANCEL CHECKPOINT]",label,JSON.stringify(await page.evaluate(selector=>({
  lang:document.documentElement.lang,
  status:[...document.querySelectorAll('[role="status"]')].map(e=>e.textContent?.trim()).filter(Boolean).slice(0,20),
  tasks:[...document.querySelectorAll('[data-semio-task-manager-task]')].map(e=>({id:e.getAttribute("data-semio-task-manager-task"),lane:e.getAttribute("data-semio-task-manager-lane"),state:e.getAttribute("data-semio-task-manager-state"),progress:e.querySelector('[data-semio-task-manager-progress]')?.getAttribute("data-semio-task-manager-progress"),cancel:e.querySelector('[data-semio-task-manager-cancel]')?.getAttribute("aria-label"),disabled:e.querySelector<HTMLButtonElement>('[data-semio-task-manager-cancel]')?.disabled})),
  layers:document.querySelector(selector)?.getAttribute("data-layers-json"),
  invokes:performance.getEntriesByName("semio.hop.invoke").map(e=>({action:(e as PerformanceMeasure).detail?.actionId,duration:Math.round(e.duration),start:Math.round(e.startTime)})).filter(e=>/selectPixels|cancelTypedOperation/i.test(String(e.action))).slice(-12),
}),composite)));
try{
  const response=await page.goto(address,{waitUntil:"domcontentloaded"});assert(response?.ok());
  await page.waitForFunction(()=>document.querySelector("[data-semio-os-ready],[data-semio-os-error]"),null,{timeout:180000});
  assert.equal(await page.locator("[data-semio-os-error]").count(),0);
  await dismissIntroduction(page);
  console.log("[GERMAN INITIAL CANCEL] locale",await seatLocale(page,"de"));
  await page.getByRole("button",{name:"Aufgaben",exact:true}).waitFor({timeout:30000});
  const surface=page.locator(composite).first();await surface.locator("canvas").first().waitFor({state:"visible",timeout:180000});
  await page.waitForFunction(selector=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").length>0,composite,{timeout:90000});
  await checkpoint("initial German default document");
  const initialLayers=await surface.getAttribute("data-layers-json");
  const editor=surface.getByRole("application",{name:"Bildeditor",exact:true});
  await editor.focus();await page.keyboard.press("w");
  await surface.and(page.locator('[data-scene-utility="selectWand"]')).waitFor({timeout:15000});
  const tasks=page.getByRole("button",{name:"Aufgaben",exact:true});
  const cancel=page.getByRole("button",{name:/ abbrechen$/i}).and(page.locator('[data-semio-task-manager-cancel^="operation:"]:visible'));
  if(process.argv.includes("--tasks-first")){
    await tasks.press("Enter");
    await editor.focus();
    await Promise.all([cancel.waitFor({state:"visible",timeout:15000}),page.keyboard.press("Enter")]);
  }else{
    await page.keyboard.press("Enter");
    await surface.getByRole("status").filter({hasText:/^Passende Pixel werden gesucht;/}).waitFor({timeout:15000});
    await checkpoint("Wand pending before Aufgaben");
    await tasks.click();
    await cancel.waitFor({state:"visible",timeout:15000});
  }
  const taskId=await cancel.getAttribute("data-semio-task-manager-cancel");assert(taskId?.startsWith("operation:"));
  await checkpoint("operation visible before cancel");
  await cancel.click();await checkpoint("cancel click returned");
  try {await cancel.waitFor({state:"hidden",timeout:90000});}
  catch(error){await checkpoint("cancel timeout");throw error;}
  await surface.getByRole("status").filter({hasText:/^Passende Pixel werden gesucht;/}).waitFor({state:"hidden",timeout:90000});
  await checkpoint("task and pending status retired");
  assert.equal(await surface.getAttribute("data-layers-json"),initialLayers,"Cancellation must preserve the rendered document layers and image keys");
  console.log("[GERMAN INITIAL CANCEL] native task retired",taskId);
}catch(error){await checkpoint("failure").catch(()=>undefined);throw error;}
finally{await browser.close();}
