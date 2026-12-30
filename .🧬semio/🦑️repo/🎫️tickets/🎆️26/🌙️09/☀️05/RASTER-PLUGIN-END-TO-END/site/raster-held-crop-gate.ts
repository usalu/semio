import assert from "node:assert/strict";
import sharp from "sharp";
import type { Page } from "playwright";
import { artifactLayer } from "../🔬️raster-check-driver.ts";
import fixture from "./raster-held-crop.fixture.json" with { type: "json" };

type Pixels = { data: Buffer; info: { width: number; height: number; channels: number } };
type Gate = { emptyExample(page: Page): Promise<void>; exportPixels(page: Page): Promise<Pixels>; waitForImport(page: Page, existing: string[]): Promise<void> };
type History = { cursor: number; entries: number; canUndo: boolean; canRedo: boolean };
const composite = '[data-surface-id$=":raster-composite"]';
const timeout = 180_000 * Number(process.env.RASTER_PROOF_TIME_SCALE ?? 1);

/** ✂️ Independently crops the previously published RGBA canvas. */
export async function heldCropOracle(before: Pixels): Promise<Buffer> {
  assert.deepEqual([before.info.width, before.info.height, before.info.channels], [fixture.canvas.width, fixture.canvas.height, 4]);
  return sharp(before.data, { raw: { width: before.info.width, height: before.info.height, channels: 4 } }).extract(fixture.crop).raw().toBuffer();
}

/** ⌨️ A held Crop ignores Enter, then commits the released rectangle with exact undo and redo. */
export async function verifyRasterHeldCrop(page: Page, gate: Gate): Promise<void> {
  await gate.emptyExample(page);
  const surface=page.locator(composite).first();
  const keys=async():Promise<string[]> => (JSON.parse(await surface.getAttribute("data-layers-json") ?? "[]") as {imageKey?:string}[]).flatMap(row=>row.imageKey?[row.imageKey]:[]);
  const initial=await keys();
  assert.match(String(await page.evaluate(size=>(window as any).__h.importImage(size,size,"image/png"),fixture.image.width)),/^fed p128x128\.png /u);
  await gate.waitForImport(page,initial);
  const imported=await artifactLayer(page,"Imported Image");await imported.row.press("Enter");await imported.row.and(page.getByRole("treeitem",{selected:true})).waitFor({timeout});await imported.panel.click();
  const before=await gate.exportPixels(page);const expected=await heldCropOracle(before);
  const editor=surface.getByRole("application",{name:"Image editor",exact:true});await editor.focus();await page.keyboard.press("c");
  await surface.and(page.locator('[data-scene-utility="transformCrop"]:not([data-tool-transition])')).waitFor({timeout});
  const crop=surface.getByRole("application",{name:"Crop",exact:true});await crop.waitFor({timeout});await crop.focus();
  assert.equal(fixture.trim.right%fixture.trim.keyStep,0);assert.equal(fixture.trim.bottom%fixture.trim.keyStep,0);
  for(let n=0;n<fixture.trim.right/fixture.trim.keyStep;n++)await page.keyboard.press("Shift+Alt+ArrowLeft");
  for(let n=0;n<fixture.trim.bottom/fixture.trim.keyStep;n++)await page.keyboard.press("Shift+Alt+ArrowDown");
  await page.waitForFunction(({width,height})=>{const port=document.querySelector('[data-paint2d-transform="transformCrop"]');return port?.nextElementSibling?.textContent?.includes(`${width} × ${height}`);},fixture.crop,{timeout});
  const history=page.locator("[data-history-json]").filter({visible:true}).first();
  const historyValue=async():Promise<History>=>JSON.parse(await history.getAttribute("data-history-json") ?? "null");
  const beforeHistory=await historyValue();assert.ok(Number.isSafeInteger(beforeHistory?.cursor));const beforeKeys=await keys();
  const box=await crop.boundingBox();assert.ok(box&&box.width>40&&box.height>40,"The Crop surface must be visible");
  const point={x:box.x+box.width/2,y:box.y+box.height/2};assert.ok(await crop.evaluate((node,at)=>node===document.elementFromPoint(at.x,at.y),point),"The pointer must reach the Crop surface");
  const trace=await page.evaluateHandle(()=>{const events:{type:string;key?:string;trusted:boolean;held:boolean;crop:boolean}[]=[];let held=false;const record=(event:Event)=>{if(event.type==="pointerdown")held=true;const key=event instanceof KeyboardEvent?event.key:undefined;if(event.type!=="keydown"||key==="Enter")events.push({type:event.type,key,trusted:event.isTrusted,held,crop:event.target instanceof Element&&!!event.target.closest('[data-paint2d-transform="transformCrop"]')});if(event.type==="pointerup"||event.type==="pointercancel")held=false;};for(const type of ["pointerdown","pointerup","pointercancel","keydown"])document.addEventListener(type,record,true);return{events,stop:()=>{for(const type of ["pointerdown","pointerup","pointercancel","keydown"])document.removeEventListener(type,record,true)}};});
  try {
    await page.mouse.move(point.x,point.y);await page.mouse.down();
    try {
      await page.keyboard.down("Control");await page.mouse.move(point.x+fixture.pointerDelta,point.y,{steps:4});await page.keyboard.up("Control");
      await page.keyboard.press("Enter");await page.waitForTimeout(300);
      assert.deepEqual(await historyValue(),beforeHistory,"Held Enter must not commit an intermediate crop");assert.deepEqual(await keys(),beforeKeys,"Held Enter must not replace the published layer");
      await page.keyboard.down("Control");await page.mouse.move(point.x,point.y,{steps:4});await page.keyboard.up("Control");
    } finally { await page.keyboard.up("Control");await page.mouse.up(); }
    const events=await trace.evaluate(value=>value.events);assert.ok(events.some(e=>e.type==="pointerdown"&&e.trusted&&e.crop));assert.ok(events.some(e=>e.type==="keydown"&&e.key==="Enter"&&e.trusted&&e.held&&e.crop),"A trusted Enter must reach Crop while the pointer is held");assert.ok(events.some(e=>e.type==="pointerup"&&e.trusted&&e.crop),"A trusted pointer release must reach Crop");
  } finally {await trace.evaluate(value=>value.stop());await trace.dispose();}
  await crop.focus();await page.keyboard.press("Enter");
  const waitCursor=async(cursor:number)=>{const witness=await page.waitForFunction(expected=>{const node=[...document.querySelectorAll("[data-history-json]")].find(element=>element.getClientRects().length>0);return JSON.parse(node?.getAttribute("data-history-json")??"null")?.cursor===expected;},cursor,{timeout,polling:250});await witness.dispose();};
  await waitCursor(beforeHistory.cursor+1);
  const cropped=await gate.exportPixels(page);assert.deepEqual([cropped.info.width,cropped.info.height,cropped.info.channels],[fixture.crop.width,fixture.crop.height,4]);assert.deepEqual(cropped.data,expected,"Crop must match the independent full RGBA extraction");
  await editor.focus();await page.keyboard.press("ControlOrMeta+z");await waitCursor(beforeHistory.cursor);const undone=await gate.exportPixels(page);assert.deepEqual(undone.info,before.info);assert.deepEqual(undone.data,before.data,"Undo must restore the exact canvas");
  await editor.focus();await page.keyboard.press("ControlOrMeta+Shift+z");await waitCursor(beforeHistory.cursor+1);const redone=await gate.exportPixels(page);assert.deepEqual(redone.info,cropped.info);assert.deepEqual(redone.data,cropped.data,"Redo must restore the exact crop");
}
