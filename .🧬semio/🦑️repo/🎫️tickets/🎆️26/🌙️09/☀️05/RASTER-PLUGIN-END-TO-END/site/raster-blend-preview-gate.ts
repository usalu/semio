import assert from "node:assert/strict";
import {setTimeout as delay} from "node:timers/promises";
import type {Page} from "playwright";
import sharp from "sharp";
import fixture from "./raster-blend-preview.fixture.json";
import {blendPreviewOracleV1} from "./raster-blend-preview-oracle.ts";

type Pixels={data:Buffer;info:{width:number;height:number;channels:number}};
type Gate={emptyExample(page:Page):Promise<void>;exportPixels(page:Page):Promise<Pixels>;menu(page:Page,group:string,label:string):Promise<void>;waitForImport(page:Page,existing:string[]):Promise<void>};
type Layer={id:string;name:string;imageKey?:string;blendMode?:string};
const selector='[data-surface-id$=":raster-composite"]',timeout=180_000;

/** 🎨️ Checks two authored modes in the live canvas and full export, with history. */
export async function verifyRasterBlendPreviewV1(page:Page,gate:Gate):Promise<void>{
 await blendPreviewOracleV1();await gate.emptyExample(page);const surface=page.locator(selector).first();
 const stack=async():Promise<Layer[]>=>JSON.parse(await surface.getAttribute("data-layers-json")??"[]");
 const keys=async()=> (await stack()).flatMap(layer=>layer.imageKey?[layer.imageKey]:[]);
 const load=async(color:number[],name:string)=>{
  const before=await keys(),[width,height]=fixture.size,pixels=Buffer.alloc(width!*height!*4);for(let i=0;i<pixels.length;i+=4)pixels.set(color,i);
  const png=await sharp(pixels,{raw:{width:width!,height:height!,channels:4}}).png().toBuffer();
  const result=await page.evaluate(async({bytes,name})=>{const data=Uint8Array.from(atob(bytes),c=>c.charCodeAt(0)),h=(window as any).__h,picked=await h.pick("Import Image");return picked==="ok"?h.give(new Blob([data],{type:"image/png"}),name):picked;},{bytes:png.toString("base64"),name});
  assert.match(String(result),new RegExp("^fed "+name+" "));await gate.waitForImport(page,before);const layer=(await stack()).find(layer=>layer.imageKey&&!before.includes(layer.imageKey));assert.ok(layer?.imageKey);return layer;
 };
 await load(fixture.lower, "blend-lower.png");
 const upper = await load(fixture.upper, "blend-upper.png");
 const row = page.getByRole("treeitem").and(page.locator("[id=" + JSON.stringify("panel:framework.panel.artifact/" + upper.id) + "]"));
 const artifact = page.getByRole("tab", { name: "Artifact", exact: true })
  .or(page.getByRole("button", { name: "Artifact", exact: true })).filter({ visible: true }).first();
 const inspection = page.getByRole("button", { name: "Inspection", exact: true }).filter({ visible: true }).first();
 const pressedInspection = page.getByRole("button", { name: "Inspection", exact: true, pressed: true }).filter({ visible: true }).first();
 const input = page.locator('[id$="raster-inspector.blendMode.input"]:visible').first();
 const show = async (open: boolean) => {
  if (open) {
   if (!(await pressedInspection.isVisible())) await inspection.click();
  } else if (await pressedInspection.isVisible()) {
   await pressedInspection.click();
   await input.waitFor({ state: "hidden", timeout: 30_000 });
  }
 };
 const waitMode=async(mode:string)=>{const witness=await page.waitForFunction(({selector,id,mode})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:Layer)=>layer.id===id&&layer.blendMode===mode),{selector,id:upper.id,mode},{timeout,polling:250});await witness.dispose();};
 const choose = async (mode: { id: string; label: string }) => {
  await show(false);
  if (!(await row.isVisible())) await artifact.click();
  await row.click({ timeout: 30_000 });
  await row.and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout: 30_000 });
  await artifact.click();
  await show(true);
  try {
   await input.waitFor({ timeout: 30_000 });
  } catch (error) {
   const state = await page.evaluate(() => ({
    focus: document.activeElement?.id,
    selected: Array.from(document.querySelectorAll('[role="treeitem"][aria-selected="true"]'), row => row.id),
    inspector: Array.from(document.querySelectorAll('[id*="raster-inspector"]'), control => control.id),
   }));
   throw new Error("Blend control unavailable " + JSON.stringify(state), { cause: error });
  }
  if (await input.evaluate(el => el.tagName === "SELECT")) await input.selectOption(mode.id);
  else {
   await input.click();
   await page.getByRole("option", { name: new RegExp("^" + mode.label + "$", "i") }).filter({ visible: true }).click();
  }
  await waitMode(mode.id);
  await show(false);
 };
 const expected=(rgba:number[])=>{const [w,h]=fixture.canvas,[iw,ih]=fixture.size,result=Buffer.alloc(w!*h!*4),left=(w!-iw!)/2,top=(h!-ih!)/2;for(let y=0;y<ih!;y++)for(let x=0;x<iw!;x++)result.set(rgba,((top+y)*w!+left+x)*4);return result;};
 const close=(actual:Uint8Array,want:ArrayLike<number>,tolerance:number)=>actual.length===want.length&&actual.every((v,i)=>Math.abs(v-want[i]!)<=tolerance);
 const exported=async(rgba:number[])=>{const want=expected(rgba),until=Date.now()+timeout;for(;;){const image=await gate.exportPixels(page);assert.deepEqual([image.info.width,image.info.height,image.info.channels],[...fixture.canvas,4]);if(image.data.length===want.length&&image.data.every((value,i)=>Math.abs(value-want[i]!)<=(want[i-i%4+3]===0?0:fixture.exportTolerance)))return image.data;assert.ok(Date.now()<until,"Blend export did not settle to expected pixels");await delay(250);}};
 const preview=async(rgba:number[])=>{
  await page.mouse.move(0,0);const until=Date.now()+timeout;for(;;){const png=await surface.screenshot(),{data,info}=await sharp(png).ensureAlpha().raw().toBuffer({resolveWithObject:true});let matches=0;
   for(let y=Math.floor(info.height*0.375);y<Math.ceil(info.height*0.625);y++)for(let x=Math.floor(info.width*0.375);x<Math.ceil(info.width*0.625);x++){const i=(y*info.width+x)*4;if(close(data.subarray(i,i+4),rgba,fixture.previewTolerance))matches++;}
   if(matches>=fixture.minPreviewPixels)return;assert.ok(Date.now()<until,"Live preview lacks the expected blend color near its center");await delay(250);}
 };
 const images=new Map<string,Buffer>();for(const mode of fixture.modes){if(mode.id!=="normal")await choose(mode);else await waitMode("normal");images.set(mode.id,await exported(mode.rgba));await preview(mode.rgba);}
 await gate.menu(page,"Edit","Undo");await waitMode("multiply");assert.deepEqual(await exported(fixture.modes[1]!.rgba),images.get("multiply"));await preview(fixture.modes[1]!.rgba);
 await gate.menu(page,"Edit","Redo");await waitMode("screen");assert.deepEqual(await exported(fixture.modes[2]!.rgba),images.get("screen"));await preview(fixture.modes[2]!.rgba);
}
