/** 🛟 Forces only the stalled worker's inactivity clock to advance in the staged editor. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import {plugin} from "bun";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {r387Pin} from "./ifc-r387-browser-sweep.ts";

const site=resolve("../ifc.semio-tech.com"),root=import.meta.dirname;
assert.equal(resolve(process.env.IFC_POC_TEST_DIR??""),site);
assert.equal(process.env.IFC_POC_TEST_MANIFEST,r387Pin);
await readPinnedStandaloneIfcSite(site,r387Pin);
plugin({name:"r387-physical-ifc-worker-liveness",setup(builder){
 builder.onLoad({filter:/ifc-worker-liveness-retry-browser[.]test[.]ts$/u},async({path})=>{
  if(path!==resolve(root,"ifc-worker-liveness-retry-browser.test.ts"))return;
  let source=await Bun.file(path).text();
  assert.equal(createHash("sha256").update(source).digest("hex"),"a1db32488f6a182637fdbe2a3025ba7e927da906afda84002bf5c282a2a6b098");
  const once=(from:string,to:string)=>{
   assert.equal(source.split(from).length,2,path);
   source=source.replace(from,()=>to);
  };
  once('import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory";','import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";');
  once('expect((await inspectStandaloneIfcPages(site)).sha256).toBe(pin);','expect((await readPinnedStandaloneIfcSite(site,pin)).size).toBe(10);');
  once('   (window as any).livenessProbe=w;',`   (window as any).livenessProbe=w;
   const schedule=window.setTimeout.bind(window);
   const accelerated:number[]=[];
   (window as any).acceleratedLivenessTimers=accelerated;
   window.setTimeout=(handler,delay,...args)=>{
    if(w.armed&&(delay===120000||delay===300000||delay===5000)){
     accelerated.push(delay);
     delay=delay===5000?150:2500;
    }
    return schedule(handler,delay,...args);
   };`);
  once('  expect(await page.evaluate(()=>(window as any).livenessProbe.terminated)).toBe(true);',`  expect(await page.evaluate(()=>(window as any).livenessProbe.terminated)).toBe(true);
  const timers=await page.evaluate(()=>(window as any).acceleratedLivenessTimers as number[]);
  expect(timers).toContain(120000);
  expect(timers).toContain(5000);
  if(phase==="preview-progress")expect(timers).toContain(300000);`);
  once('await page.locator("#editor").waitFor();','await page.locator("#editor:visible").waitFor();await page.locator("#file:enabled").waitFor({state:"attached"});');
  return {contents:source,loader:"ts",resolveDir:root};
 });
}});
