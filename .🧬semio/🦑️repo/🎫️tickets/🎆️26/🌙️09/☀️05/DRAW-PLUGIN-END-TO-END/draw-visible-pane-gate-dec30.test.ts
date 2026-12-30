import {test, expect} from "bun:test";
import {readFile} from "node:fs/promises";
import sharp from "sharp";
import {JSDOM} from "jsdom";

test("the visible-pane gate observes input and holds only detail decoding",async()=>{
 const source=await readFile(new URL("./draw-visible-pane-raster-journey-dec30.mjs",import.meta.url),"utf8");
 const prefix="await context.addInitScript(()=>{";const start=source.indexOf(prefix),end=source.indexOf("\n});\nconst page=",start);expect(start).toBeGreaterThan(-1);expect(end).toBeGreaterThan(start);
 const dom=new JSDOM(),w=dom.window;let decoded=0;w.HTMLImageElement.prototype.decode=async()=>{decoded++;};
 new Function("HTMLImageElement","atob","globalThis",source.slice(start+prefix.length,end))(w.HTMLImageElement,w.atob.bind(w),w);
 const png=async(width:number,height:number)=>`data:image/png;base64,${(await sharp({create:{width,height,channels:3,background:"white"}}).png().toBuffer()).toString("base64")}`;
 const low=w.document.createElement("img");low.src=await png(2048,64);await low.decode();const gate=(w as any).__drawVisiblePaneGate;expect(gate.preview).toBe(1);expect(decoded).toBe(1);
 w.dispatchEvent(new w.KeyboardEvent("keydown",{key:"a"}));expect(gate.input).toBe(1);
 const high=w.document.createElement("img");high.src=await png(3072,96);let settled=false;const pending=high.decode().then(()=>{settled=true;});await Promise.resolve();expect(gate.detail).toBe(1);expect(settled).toBe(false);expect(decoded).toBe(1);
 gate.release();await pending;expect(settled).toBe(true);expect(decoded).toBe(2);w.close();
});
