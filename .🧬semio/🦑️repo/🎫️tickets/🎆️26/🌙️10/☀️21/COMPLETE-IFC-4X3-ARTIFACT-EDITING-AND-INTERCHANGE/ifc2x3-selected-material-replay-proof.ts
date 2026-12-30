/** 🧵 Verifies selected IFC2X3 source projection with a replayed material assignment. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {chromium} from "playwright";
import {candidate,closeStaticSite,inventory,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";

const manifest=process.env.IFC_POC_TEST_MANIFEST;
assert.ok(manifest);
assert.equal((await inventory()).sha256,manifest);
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc");
const {server,origin}=await serveStaticSite(candidate),browser=await chromium.launch();
try{
  const page=await browser.newPage();
  await page.goto(origin);
  await page.locator("#language").selectOption("en");
  await page.locator("#editor").waitFor({state:"visible"});
  await page.evaluate(()=>{
    const file=document.createElement("input");
    file.id="native-proof-file";
    file.type="file";
    document.body.append(file);
  });
  await page.locator("#native-proof-file").setInputFiles(fixture);
  const project=(proposedMaterial:number|null)=>page.evaluate(async material=>{
    const file=document.querySelector<HTMLInputElement>("#native-proof-file")!.files![0]!;
    const url=new URL("./edition-worker.js",location.href);
    url.searchParams.set("v",document.documentElement.dataset.ifcWorkerVersion!);
    const worker=new Worker(url,{type:"module"});
    try{
      return await new Promise<any>((resolve,reject)=>{
        const timeout=setTimeout(()=>reject(Error("Selected IFC projection timeout")),30000);
        worker.onerror=event=>{clearTimeout(timeout);reject(Error(event.message));};
        worker.onmessage=({data})=>{
          if(data.kind==="progress")return;
          clearTimeout(timeout);
          resolve(data);
        };
        const replay=material===null?[]:[{kind:"replaceOccurrenceMaterial",product:44n,relation:51n,original:52n,replacement:BigInt(material)}];
        worker.postMessage({kind:"selected-source",edition:"IFC2X3",source:file,product:44n,revision:"proof-revision",requestId:"material-replay",replay});
      });
    }finally{worker.terminate();}
  },proposedMaterial);
  const original=await project(null),edited=await project(217),refused=await project(44);
  assert.equal(original.kind,"selected-source");
  assert.equal(edited.kind,"selected-source");
  assert.equal(edited.product,44n);
  assert.equal(edited.requestId,"material-replay");
  assert.ok(original.preview.meshes.length>0);
  assert.deepEqual(edited.preview.meshes,original.preview.meshes);
  assert.equal(refused.kind,"error");
  assert.match(refused.message,/ifc.material-replace.input/);
  console.log(JSON.stringify({manifest,product:44,originalMaterial:52,editedMaterial:217,meshCount:edited.preview.meshes.length,geometryExact:true,invalidReplayRefused:true}));
}finally{await browser.close();await closeStaticSite(server)}
