/** 📐 Probes the emitted worker's bounded selected-body and refusal protocol. */
import {expect,test} from "bun:test";
import {chromium} from "playwright";
import {candidate,closeStaticSite,inventory,openFixture,rows,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";

for(const row of rows)test(row.edition+" emitted worker returns the original body and refuses invalid requests",async()=>{
 const pin=process.env.IFC_POC_TEST_MANIFEST;if(pin)expect((await inventory()).sha256).toBe(pin);
 const {server,origin}=await serveStaticSite(candidate),browser=await chromium.launch();
 try{
  const page=await browser.newPage();page.setDefaultTimeout(30000);const bytes=await openFixture(page,origin,row.file);await page.evaluate(()=>{const input=document.createElement("input");input.type="file";input.id="runtime-proof-input";input.hidden=true;document.body.append(input)});await page.locator("#runtime-proof-input").setInputFiles({name:row.file,mimeType:"application/octet-stream",buffer:bytes});
  const probe=async(product:number,edition:string)=>page.evaluate(async ({product,edition})=>{
   const file=(document.querySelector("#runtime-proof-input") as HTMLInputElement).files![0]!,url=new URL("./edition-worker.js",location.href),version=document.documentElement.dataset.ifcWorkerVersion;url.searchParams.set("v",version!);
   const worker=new Worker(url,{type:"module"}),progress:{phase:string;completed:number;total:number}[]=[];
   return await new Promise<any>((resolve,reject)=>{
    const timer=setTimeout(()=>{worker.terminate();reject(Error("selected worker timeout"))},60000);
    worker.onerror=event=>{clearTimeout(timer);worker.terminate();reject(Error(event.message))};
    worker.onmessage=({data})=>{if(data.kind==="progress"){progress.push(data);return}clearTimeout(timer);worker.terminate();if(data.kind==="error"){resolve({kind:data.kind,message:data.message,progress});return}const meshes=data.preview.meshes,vertices=meshes.flatMap((m:any)=>m.positions),bounds=[0,1,2].map(axis=>[Math.min(...vertices.map((p:number[])=>p[axis])),Math.max(...vertices.map((p:number[])=>p[axis]))]);resolve({kind:data.kind,product:String(data.product),triangles:meshes.reduce((sum:number,m:any)=>sum+m.indices.length/3,0),vertices:vertices.length,bounds,progress})};
    worker.postMessage({kind:"selected-source",edition,source:file,product:BigInt(product),revision:"runtime-proof",requestId:"runtime-proof"});
   });
  },{product,edition});
  const invalid=await probe(0,row.edition);expect(invalid.kind).toBe("error");expect(invalid.message).toContain("ifc.selected.input");
  const wrong=await probe(row.id,row.edition==="IFC4"?"IFC2X3":"IFC4");expect(wrong.kind).toBe("error");expect(wrong.message).toContain("ifc.selected.edition");
  const absent=await probe(999999999,row.edition);expect(absent.kind).toBe("error");expect(absent.message).toContain("selected-product-has-no-representation");
  const body=await probe(row.id,row.edition);expect(body.kind).toBe("selected-source");expect(body.product).toBe(String(row.id));expect(body.vertices).toBe(1814);expect(body.triangles).toBe(3624);for(const [axis,pair] of [[9.7025,16.565],[9.185,13.8975],[0.3,2.7375]].entries())for(const [side,value] of pair.entries())expect(Math.abs(body.bounds[axis][side]-value)).toBeLessThan(1e-7);
  const work=body.progress.filter((value:any)=>value.phase==="prototype-preview");expect(work.length).toBeGreaterThan(0);expect(work.every((value:any)=>value.total===8000000&&value.completed<=value.total)).toBe(true);
  if(pin)expect((await inventory()).sha256).toBe(pin);
 }finally{await browser.close();await closeStaticSite(server)}
},180000);
