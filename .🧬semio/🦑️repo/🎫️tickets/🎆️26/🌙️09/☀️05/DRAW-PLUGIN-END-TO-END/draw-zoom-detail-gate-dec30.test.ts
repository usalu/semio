import {test, expect} from "bun:test";
import {readFile} from "node:fs/promises";
import sharp from "sharp";
import {JSDOM} from "jsdom";

test("the journey gate holds only the 3072×96 PNG decode until release",async()=>{
 const source=await readFile(new URL("./draw-zoom-detail-journey-dec30.mjs",import.meta.url),"utf8");
 const start=source.indexOf("await context.addInitScript(() => {"),end=source.indexOf("\n});\nconst page",start);expect(start).toBeGreaterThan(-1);expect(end).toBeGreaterThan(start);
 const body=source.slice(start+"await context.addInitScript(() => {".length,end);const dom=new JSDOM();const w=dom.window;
 let decoded=0;w.HTMLImageElement.prototype.decode=async()=>{decoded++;};
 new Function("HTMLImageElement","atob","globalThis",body)(w.HTMLImageElement,w.atob.bind(w),w);
 const png=async(width:number,height:number)=>`data:image/png;base64,${(await sharp({create:{width,height,channels:3,background:"white"}}).png().toBuffer()).toString("base64")}`;
 const low=w.document.createElement("img");low.src=await png(2048,64);await low.decode();expect(decoded).toBe(1);expect((w as any).__drawQualityGate.preview).toBe(1);
 const watch=(w as any).__drawInputWatch;expect(watch.count).toBe(0);w.dispatchEvent(new w.KeyboardEvent("keydown",{key:"a"}));expect(watch.count).toBe(1);
 const high=w.document.createElement("img");high.src=await png(3072,96);let settled=false;const pending=high.decode().then(()=>{settled=true;});await Promise.resolve();expect(settled).toBe(false);expect((w as any).__drawQualityGate.held).toBe(1);
 (w as any).__drawQualityGate.release();await pending;expect(settled).toBe(true);expect(decoded).toBe(2);w.close();
});
