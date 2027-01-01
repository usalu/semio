/** 🧪 Verifies the production GPU publication path against exact mixed coverage expectations. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium} from "playwright";

test("the shared GPU layer resolves one edge, blends once, and preserves ordered picks",async()=>{
 const bundle=await Bun.build({entrypoints:[resolve(import.meta.dirname,"ifc-mixed-gpu-frame-browser-entry.ts")],target:"browser",format:"iife"});
 expect(bundle.success).toBe(true);
 const browser=await chromium.launch({args:["--enable-unsafe-swiftshader"]});
 try{
  const page=await browser.newPage();
  await page.setContent("<!doctype html><meta charset=utf-8><title>Viewport sample proof</title>");
  await page.addScriptTag({content:await bundle.outputs[0]!.text()});
  const result=await page.evaluate(()=>Reflect.get(globalThis,"verifyMixedGpuFrame")());
  expect(result.painted).toBe(true);
  expect(result.picks).toEqual([0,1,2,3,4]);
  for(const sample of [result.diagonal,result.under,result.far]){
   expect(Math.abs(sample[0]-128)).toBeLessThanOrEqual(1);
   expect(Math.abs(sample[1]-127)).toBeLessThanOrEqual(1);
   expect(sample.slice(2)).toEqual([0,255]);
  }
  expect(result.cover).toEqual([0,0,255,255]);
 }finally{await browser.close();}
},30_000);
