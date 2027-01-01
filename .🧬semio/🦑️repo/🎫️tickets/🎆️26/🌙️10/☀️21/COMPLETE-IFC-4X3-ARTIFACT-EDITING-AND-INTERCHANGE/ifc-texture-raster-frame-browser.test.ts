/** 🔬 Checks visible-frame texture custody under ordinary IFC editor navigation. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {readFile} from "node:fs/promises";
import {chromium,type Page} from "playwright";
import {makeIfcTexturePreviewFixture} from "./ifc-texture-preview-fixture.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import vector from "./ifc-texture-preview.json";

type Vertex={world:number[];screen:number[];weights:number[];uv:number[]};
type Witness={typeId:string|null;revision:number;section:{axis:string;offset:number;side:string}|null;
 rows:{side:string;cornerOffset:number;sourceIndices:number[];source:number[][];corners:Vertex[]}[]};
const dir=resolve(process.env.IFC_POC_TEST_DIR!),pin=process.env.IFC_POC_TEST_MANIFEST!;
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);

async function witness(page:Page,typeId:string|null,section:boolean){
 const value=await page.waitForFunction(({typeId,section})=>{
  const result=(window as any).__ifcReadRasterFrame?.();
  return result?.typeId===typeId&&Boolean(result.section)===section&&result.rows.length?result:false;
 },{typeId,section});
 try{return await value.jsonValue() as Witness;}finally{await value.dispose();}
}

function verifyAffine(rows:Witness["rows"]){
 for(const row of rows)for(const vertex of row.corners){
  expect(vertex.weights.reduce((sum,value)=>sum+value,0)).toBeCloseTo(1,11);
  expect(Math.min(...vertex.weights)).toBeGreaterThanOrEqual(0);
  for(let axis=0;axis<3;axis++)expect(vertex.world[axis]).toBeCloseTo(vertex.weights.reduce((sum,w,i)=>sum+w*row.source[i]![axis]!,0),11);
 }
}

async function verifyPaint(page:Page,row:Witness["rows"][number]){
 const pixel=await page.locator("#view").evaluate((element:HTMLCanvasElement,row)=>{
  const [a,b,c]=row.corners,[x,y]=([0,1] as const).map(axis=>
   Math.floor(a.screen[axis]!*0.19+b.screen[axis]!*0.28+c.screen[axis]!*0.53));
  const ax=a.screen[0]!,ay=a.screen[1]!,bx=b.screen[0]!-ax,by=b.screen[1]!-ay,cx=c.screen[0]!-ax,cy=c.screen[1]!-ay;
  const dx=x!+0.5-ax,dy=y!+0.5-ay,det=bx*cy-cx*by;
  const wb=(dx*cy-dy*cx)/det,wc=(bx*dy-by*dx)/det,wa=1-wb-wc;
  const [u,v]=([0,1] as const).map(axis=>wa*a.uv[axis]!+wb*b.uv[axis]!+wc*c.uv[axis]!);
  return {u,v,rgba:Array.from(element.getContext("2d")!.getImageData(x!,y!,1,1).data)};
 },row);
 const index=(value:number)=>((Math.floor(value)%2)+2)%2;
 expect(pixel.rgba).toEqual(vector.expectedPixels[index(pixel.u!)+index(pixel.v!)*2]!.rgba);
}

test("actual textured type and section frames bind output to the visible revision and paint",async()=>{
 await readPinnedStandaloneIfcSite(dir,pin);
 const {origin,server}=await serveStaticSite(dir),browser=await chromium.launch();
 try{
  const page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true});
  page.setDefaultTimeout(16000);
  await page.addInitScript(()=>{(window as any).__ifcRasterProbeEnabled=true;});
  await page.goto(origin);
  await page.locator("#language").selectOption("en");
  await page.locator("#editor").waitFor();
  const type=await makeIfcTexturePreviewFixture();
  await page.locator("#file").setInputFiles({name:"raster-type.ifc",mimeType:"application/x-ifc",buffer:type});
  await page.locator("#entity").selectOption("43");
  await page.locator("#type-preview").click();
  const typed=await witness(page,"43",false);
  expect(typed.rows.map(row=>row.sourceIndices)).toEqual([[0,1,2],[0,2,3]]);
  verifyAffine(typed.rows);
  await verifyPaint(page,typed.rows[0]!);

  const placed=await makeIfcTexturePreviewFixture({placed:true});
  await page.locator("#file").setInputFiles({name:"raster-placed.ifc",mimeType:"application/x-ifc",buffer:placed});
  await page.locator("#entity").selectOption("1001");
  const original=await witness(page,null,false);
  expect(original.rows).toHaveLength(2);
  const stale=await page.evaluate(()=>{
   const old=(window as any).__ifcReadRasterFrame;
   const control=document.querySelector<HTMLInputElement>("#section-enabled")!;
   control.click();
   return old()===undefined;
  });
  expect(stale).toBe(true);
  const clipped=await witness(page,null,true);
  expect(clipped.section).toMatchObject({axis:"x",side:"positive"});
  expect(clipped.rows).toHaveLength(3);
  verifyAffine(clipped.rows);
  expect(clipped.rows.flatMap(row=>row.corners).some(vertex=>vertex.weights.includes(.5))).toBe(true);
  await verifyPaint(page,clipped.rows[0]!);
  const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
  expect(await readFile(await download.path())).toEqual(placed);
 }finally{await browser.close();await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(dir,pin);
},65000);
