/** 🖥️ Exercises actual mixed-repeat IFC type and placed previews with native export. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium,webkit,type Page} from "playwright";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {makeSignedMappedTextureFixture} from "./ifc-texture-signed-mapped-fixture.ts";
import cases from "./ifc-texture-signed-cases.json";
import image from "./ifc-texture-preview.json";

const software=process.env.IFC_CPU_REPEAT_TEST==="1";
const signed=process.env.IFC_SIGNED_GPU_TEST??(software?"webkit":undefined);
const gpu=!software&&(process.env.IFC_MIXED_GPU_TEST==="1"||!!signed);
const browserType=signed==="webkit"?webkit:chromium;
const installed=process.env.IFC_REPEAT_INSTALLED_TEST==="1";
const directory=resolve(import.meta.dirname,installed?(process.env.IFC_POC_TEST_DIR??"🗑️generated/repeat-cpu4-auth"):software?"🗑️generated/repeat-cpu3-auth":signed?"🗑️generated/mixed-gpu3c-auth":gpu?"🗑️generated/mixed-gpu2-auth":"🗑️generated/mixed-editor-auth");
const pin=installed?"97b053b2a090ff9f150721fb2913cb5682a145c2dcfe8707c190eb4b9e7911f4":software?"bbd454b92c5946d94021449a5a0f7b0faa91fc38149b59830a9680788628469c":signed?"9b5fcdf4114b30bf2e0701d6544be0caf106020bfec170f23e3c847035fdfe24":gpu?"3c6a6777e3009f74e8839f0b0697c15d6ace0989bd112d2a50eea21cce7219c7":"d8a9d56f904060270fac9e725edf466df4346a650607665c12ca60ad58fa14e1";
const hosting=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(hosting).href);
const vector=signed?cases.cases[0]!:cases.cases.find(row=>!row.repeatT&&row.scale===null)!;
const axisSamples=[-.75,-.25,.25,.75];
const sampleRows=signed?[-.69,-.48,.23,.47]:axisSamples.map(y=>y+0.11);
const coordinates=sampleRows.flatMap(y=>axisSamples.map(x=>[x,y] as const));

async function drawReceipts(page:Page){
 await page.addInitScript(disableWebGl=>{
  let copies=0,images=0,most=0;
  const painted=new WeakSet<HTMLCanvasElement>(),gpuSources=new WeakSet<HTMLCanvasElement>();
  const uploads=new WeakMap<HTMLCanvasElement,number>();
  Reflect.set(globalThis,"__textureFrameReceipt",()=>({copies,images,most}));
  const context=HTMLCanvasElement.prototype.getContext;
  HTMLCanvasElement.prototype.getContext=function(this:HTMLCanvasElement,...args:unknown[]){
   if(args[0]==="webgl2"&&disableWebGl)return null;
   const result=Reflect.apply(context,this,args);
   if(args[0]==="webgl2"&&result)gpuSources.add(this);
   return result;
  } as typeof context;
  const draw=CanvasRenderingContext2D.prototype.drawImage;
  CanvasRenderingContext2D.prototype.drawImage=function(this:CanvasRenderingContext2D,...args:unknown[]){
   Reflect.apply(draw,this,args);
   const from=args[0];
   if(!(from instanceof HTMLCanvasElement)||!(gpuSources.has(from)||painted.has(from)))return;
   if(this.canvas.id==="view")copies++;
   else painted.add(this.canvas);
  } as typeof draw;
  if(disableWebGl){
   const put=CanvasRenderingContext2D.prototype.putImageData;
   CanvasRenderingContext2D.prototype.putImageData=function(this:CanvasRenderingContext2D,...args:unknown[]){
    Reflect.apply(put,this,args);
    const image=args[0];
    if(image instanceof ImageData&&image.width===this.canvas.width&&image.height===this.canvas.height&&
       image.width>32&&image.height>32)painted.add(this.canvas);
   } as typeof put;
  }else if(typeof WebGL2RenderingContext!=="undefined"){
   const upload=WebGL2RenderingContext.prototype.texImage2D;
   WebGL2RenderingContext.prototype.texImage2D=function(this:WebGL2RenderingContext,...args:unknown[]){
    Reflect.apply(upload,this,args);
    const image=args[5];
    if(args.length!==6||!(image instanceof HTMLCanvasElement))return;
    const count=(uploads.get(image)??0)+1;
    uploads.set(image,count);images++;most=Math.max(most,count);
   } as typeof upload;
  }
 },software);
}

const receipt=()=>Reflect.get(globalThis,"__textureFrameReceipt")() as {copies:number;images:number;most:number};
async function publishedAfter(page:Page,count:number,type:boolean,section=false){
 await page.waitForFunction(({count,type,section,receipt})=>
  (!receipt||Reflect.get(globalThis,"__textureFrameReceipt")().copies>count)&&
  document.querySelector<HTMLElement>("#frame-controls")?.hidden&&
  document.querySelector<HTMLButtonElement>("#download-preview")?.disabled===false&&
  document.querySelector("#type-preview")?.textContent?.trim()===(type?"Return to model":"Preview type geometry")&&
  document.querySelector<HTMLInputElement>("#section-enabled")?.checked===section,
 {count,type,section,receipt:!!signed});
}

async function viewPixels(page:Page,fit:boolean){
 const view=page.locator("#view");
 await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.includes("Pixel texture"));
 await view.screenshot();
 return view.evaluate((canvas:HTMLCanvasElement,{samples,fit})=>{
  const context=canvas.getContext("2d")!,base=Math.min(canvas.width,canvas.height)*.35;
  const c=Math.cos(.7),s=Math.sin(.7),pitch=Math.sin(.5),extent=2*(c+s)*base;
  const scale=base*(fit?Math.min(canvas.width*.8/extent,canvas.height*.8/(extent*pitch)):1);
  return samples.map(([x,y])=>Array.from(context.getImageData(Math.round(canvas.width/2+(c*x-s*y)*scale),
   Math.round(canvas.height/2+pitch*(s*x+c*y)*scale),1,1).data));
 },{samples:coordinates,fit});
}

test((software?"WebKit exact CPU repeat":signed?signed+" signed GPU repeat":"actual mixed repeat")+" preserves native section and export behavior",async()=>{
 await readPinnedStandaloneIfcSite(directory,pin);
 const {origin,server}=await serveStaticSite(directory);
 try{
  const browser=await browserType.launch(gpu&&browserType===chromium?{args:["--enable-unsafe-swiftshader"]}:{});
  try{
   const page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true});
   page.setDefaultTimeout(15000);
   if(signed)await drawReceipts(page);
   await page.goto(origin);
   await page.locator("#language").selectOption("en");
   await page.locator("#editor").waitFor();
   const authored=await makeSignedMappedTextureFixture(vector);
   for(const axis of signed?["s"]:["s","t"]){
    const source=axis==="s"?authored:authored.replace("#57=IFCPIXELTEXTURE(.T.,.F.,","#57=IFCPIXELTEXTURE(.F.,.T.,");
    if(axis==="t")expect(source).not.toEqual(authored);
    const buffer=Buffer.from(source),filename="mixed-repeat-"+axis+".ifc";
    await page.locator("#file").setInputFiles({name:filename,buffer,mimeType:"application/x-ifc"});
    await page.waitForFunction(name=>document.querySelector("#document-filename")?.textContent?.includes(name),filename);
    const [lower,right,top]=vector.coordinates;
    const index=(a:number,b:number,x:number,repeat:boolean)=>{
     const uv=(a+(x+1)*(b-a)/2)*(vector.scale??1);
     const normalized=repeat?uv-Math.floor(uv):Math.max(0,Math.min(1,uv));
     return Math.min(1,Math.floor(normalized*2));
    };
    const expected=coordinates.map(([x,y])=>image.expectedPixels[
     index(lower![0]!,right![0]!,x,!!signed||axis==="s")+2*index(lower![1]!,top![1]!,y,!!signed||axis==="t")
    ]?.rgba);
    let previous=signed?(await page.evaluate(receipt)).copies:0;
    await page.locator("#entity").selectOption("1001");
    await publishedAfter(page,previous,false);
    expect(await viewPixels(page,false)).toEqual(expected);
    await page.locator("#entity").selectOption("43");
    previous=signed?(await page.evaluate(receipt)).copies:0;
    await page.locator("#type-preview").click();
    await publishedAfter(page,previous,true);
    expect(await viewPixels(page,true)).toEqual(expected);
    const section=page.locator("#section-enabled");
    const before=signed?await page.evaluate(receipt):undefined;
    if(before){expect(before.copies).toBeGreaterThan(0);if(!software)expect(before.images).toBeGreaterThan(0);}
    await section.check();
    await publishedAfter(page,before?.copies??0,true,true);
    const clipped=await viewPixels(page,true);
    for(const [i,[x]] of coordinates.entries()){
     if(x>.3)expect(clipped[i]).toEqual(expected[i]);
     if(x<-.3)expect(clipped[i]).not.toEqual(expected[i]);
    }
    if(before&&!software){
     const after=await page.evaluate(receipt);
     expect(after.images).toBe(before.images);
     expect(after.most).toBe(1);
    }
    await section.uncheck();
    const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
    expect(await readFile(await file.path())).toEqual(buffer);
   }
  }finally{await browser.close();}
 }finally{await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(directory,pin);
},100000);
