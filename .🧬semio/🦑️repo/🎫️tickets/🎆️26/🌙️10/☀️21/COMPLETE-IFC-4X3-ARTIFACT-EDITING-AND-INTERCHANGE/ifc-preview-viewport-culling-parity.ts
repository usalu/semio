/** ⏱️ Measures exact zoomed IFC viewport parity and relative painter work in Chromium. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";

const generated=resolve(import.meta.dirname,"🗑️generated");
const source=resolve(root,"🧪️fixtures/official/reinforcing-assembly.ifc");
const bytes=await readFile(source);
const digest=(buf:Uint8Array|string)=>createHash("sha256").update(buf).digest("hex");
assert.equal(digest(bytes),"4ae0a9b011cd7b56d811afb49ff6aa469466c577ddb52f7ca2693183fa1c645a");
const [candidateName="viewport-culling-a",candidatePin="e66299d32d55a9ab2a39c25af7bd43974d35c4ce94bd883296224194e2ba662f",profile="desktop"]=process.argv.slice(2);
assert.match(candidateName,/^viewport-[a-z-]+$/u);
assert.match(candidatePin,/^[0-9a-f]{64}$/u);
assert.ok(profile==="desktop"||profile==="mobile");
const device=profile==="mobile"?{viewport:{width:390,height:844},deviceScaleFactor:2,isMobile:true,hasTouch:true}:{viewport:{width:1100,height:875}};
const builds=[
  {name:"R308",path:resolve(generated,"r308-a"),pin:"d105cc67c6beb68cb13dfc9d7da8470aff3627deb71e724eebb102fe0aea9ba4"},
  {name:"culled",path:resolve(generated,candidateName),pin:candidatePin},
];
const verify=async()=>{
  for(const build of builds) assert.equal((await inspectStandaloneIfcPages(build.path)).sha256,build.pin);
};
await verify();
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
const servers=await Promise.all(builds.map(build=>serveStaticSite(build.path)));
const browser=await chromium.launch();
const rows:{name:string;fit:string;zoom:string;selection:string;highlight:string;wireframe:string;elapsed:number;strokeCalls:number;diagnostics:string|null}[]=[];

try {
  for(const index of profile==="mobile"?[0,1,1,0]:[0,1,1,0,0,1]){
    const page=await browser.newPage({...device,acceptDownloads:true});
    page.setDefaultTimeout(25000);
    try {
      await page.addInitScript(()=>{
        let count=0;
        Object.defineProperty(globalThis,"strokeCount",{get:()=>count,set:()=>{count=0}});
        const native=CanvasRenderingContext2D.prototype.stroke;
        CanvasRenderingContext2D.prototype.stroke=function(path?:Path2D){count++;if(path)native.call(this,path);else native.call(this);};
      });
      await page.goto(servers[index].origin);
      await page.locator("#language").selectOption("en");
      await page.locator("#editor").waitFor();
      const ready=async()=>{
        await page.evaluate(()=>new Promise<void>(done=>requestAnimationFrame(()=>requestAnimationFrame(()=>done()))));
        await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.startsWith("Ready")&&
          document.querySelector("#frame-controls")?.hasAttribute("hidden")&&document.querySelector("#download-preview")?.matches(":enabled"));
      };
      const canvas=page.locator("#view"),raster=async()=>digest(await canvas.evaluate((el:HTMLCanvasElement)=>el.toDataURL()));
      await page.locator("#file").setInputFiles(source);
      await ready();
      const fit=await raster();
      await page.locator("#plus").evaluate((plus:HTMLButtonElement)=>{for(let i=0;i<7;i++)plus.click();});
      await ready();
      await page.evaluate(()=>Object.assign(globalThis,{strokeCount:0}));
      const start=performance.now();
      await page.locator("#right").click();
      await ready();
      const elapsed=performance.now()-start;
      const strokeCalls=await page.evaluate(()=>(globalThis as typeof globalThis & {strokeCount:number}).strokeCount);
      const zoom=await raster();
      assert.notEqual(fit,zoom);
      const hit=await canvas.evaluate((el:HTMLCanvasElement)=>{
        const {width,height}=el,context=el.getContext("2d")!,rgba=context.getImageData(0,0,width,height).data;
        const x0=Math.floor(width/2),y0=Math.floor(height/2);
        for(let distance=0;distance<Math.min(x0,y0);distance+=3){
          for(let offset=-distance;offset<=distance;offset+=3)for(const [x,y] of [[x0+offset,y0+distance],[x0+offset,y0-distance],[x0+distance,y0+offset],[x0-distance,y0+offset]]){
            if(rgba[(y*width+x)*4+3]!==255)continue;
            return{x:el.clientLeft+(x+0.5)*el.clientWidth/width,y:el.clientTop+(y+0.5)*el.clientHeight/height};
          }
        }
        throw Error("No opaque pick witness");
      });
      await canvas.click({position:hit});
      await page.waitForFunction(()=>Boolean((document.querySelector("#entity") as HTMLSelectElement)?.value));
      await ready();
      const selection=await page.locator("#entity").inputValue(),highlight=await raster();
      await page.locator("#wireframe").click();
      await ready();
      const wireframe=await raster();
      const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
      assert.deepEqual(await readFile(await download.path()),bytes);
      await page.locator("#diagnostics summary").click();
      const diagnostics=await page.locator("#diagnostic-rows").textContent();
      const row={name:builds[index]!.name,fit,zoom,selection,highlight,wireframe,elapsed,strokeCalls,diagnostics};
      rows.push(row);
      console.log(JSON.stringify({...row,diagnostics:undefined}));
    } finally {await page.close();}
  }
  for(const key of ["fit","zoom","selection","highlight","wireframe","diagnostics"] as const){
    assert.equal(new Set(rows.map(row=>row[key])).size,1,key+" changed");
  }
  const median=(values:number[])=>{
    values.sort((a,b)=>a-b);
    return (values[Math.floor((values.length-1)/2)]!+values[Math.floor(values.length/2)]!)/2;
  };
  const medians=Object.fromEntries(builds.map(({name})=>{
    const trials=rows.filter(row=>row.name===name);
    return [name,{elapsed:median(trials.map(row=>row.elapsed)),strokeCalls:median(trials.map(row=>row.strokeCalls))}];
  }));
  assert.ok(medians.culled.strokeCalls<medians.R308.strokeCalls);
  await verify();
  console.log(JSON.stringify({profile,browser:browser.version(),fixture:digest(bytes),medians,exactNative:true,identicalRaster:true,identicalPicking:true,identicalDiagnostics:true}));
} finally {
  await browser.close();
  await Promise.all(servers.map(({server})=>closeStaticSite(server)));
}
