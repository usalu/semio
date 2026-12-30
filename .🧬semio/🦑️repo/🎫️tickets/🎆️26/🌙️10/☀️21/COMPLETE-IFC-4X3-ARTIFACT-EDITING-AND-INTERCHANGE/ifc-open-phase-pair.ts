/** ⏱️ Measures the authentic native STEP open path through worker and frame publication. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-split-inventory.ts";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";

const directory=resolve(import.meta.dirname,"🗑️generated");
const [base,basePin,candidate,candidatePin]=process.argv.slice(2);
assert.ok([base,candidate].every(value=>/^[a-z0-9-]+$/u.test(value)));
assert.ok([basePin,candidatePin].every(value=>/^[a-f0-9]{64}$/u.test(value)));
const targets=[[base,basePin],[candidate,candidatePin]] as const;
const verify=async()=>{for(const [folder,pin] of targets)assert.equal((await inspectStandaloneIfcPages(resolve(directory,folder))).sha256,pin);};
const fixture=resolve(root,"🧪️fixtures/official-cert/Infra-Landscaping.ifc"),bytes=await readFile(fixture);
assert.equal(createHash("sha256").update(bytes).digest("hex"),"378f25564c4fc969225370e322e8ec0d16ce52239e68dd5572e4681879e33fca");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
await verify();
const sites=await Promise.all(targets.map(([folder])=>serveStaticSite(resolve(directory,folder))));
const browser=await chromium.launch();
const pixels=new Set<string>();
try{
  for(const which of [0,1,1,0,0,1]){
    const page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true});
    try{
      const errors:string[]=[];
      page.on("pageerror",error=>errors.push(String(error)));
      await page.addInitScript(()=>{
        let start=0,last=0,frameGap=0,handle=0,framing=0,running=false,batches=0;
        const phases=new Map<string,number>(),paints:number[]=[];
        const elapsed=()=>Math.round(10*(performance.now()-start))/10;
        const phase=(name:string)=>{if(running&&!phases.has(name))phases.set(name,elapsed());};
        const Base=window.Worker;
        class ObservedWorker extends Base {
          constructor(...args:ConstructorParameters<typeof Worker>){
            super(...args);
            this.addEventListener("message",event=>{
              if(!running||typeof event.data?.kind!=="string")return;
              const {kind}=event.data;
              if(kind==="progress"&&typeof event.data.phase==="string")phase(event.data.phase);
              else{phase(kind);if(kind==="ifc4x3-batch")batches++;}
            });
          }
          postMessage(message:unknown,options?:StructuredSerializeOptions|Transferable[]){
            const kind=(message as {kind?:string}|null)?.kind;
            if(typeof kind==="string")phase("request:"+kind);
            if(Array.isArray(options))return super.postMessage(message,options);
            return super.postMessage(message,options);
          }
        }
        window.Worker=ObservedWorker;
        const context=CanvasRenderingContext2D.prototype,draw=context.drawImage;
        context.drawImage=function(...args:Parameters<typeof draw>){
          const result=draw.apply(this,args);
          if(running&&this.canvas.id==="view")paints.push(elapsed());
          return result;
        };
        (window as any).__ifcOpenTrace={
          start(){
            start=performance.now();last=0;frameGap=0;framing=0;running=true;batches=0;phases.clear();paints.length=0;
            let tick=(time:number)=>{if(last)frameGap=Math.max(frameGap,time-last);last=time;if(document.querySelector("#status")?.textContent?.startsWith("Ready"))framing ||= elapsed();handle=requestAnimationFrame(tick);};
            handle=requestAnimationFrame(tick);
          },
          stop(){running=false;cancelAnimationFrame(handle);return {total:elapsed(),ready:framing,frameGap,phases:[...phases],paints,batches};}
        };
      });
      await page.goto(sites[which]!.origin);
      await page.locator("#language").selectOption("en");
      await page.locator("#editor").waitFor();
      await page.evaluate(()=>(window as any).__ifcOpenTrace.start());
      await page.locator("#file").setInputFiles(fixture);
      await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.startsWith("Ready")&&document.querySelector("#frame-controls")?.hasAttribute("hidden")&&!(document.querySelector("#download-preview") as HTMLButtonElement)?.disabled,null,{timeout:45000});
      await page.evaluate(()=>new Promise<void>(ok=>requestAnimationFrame(()=>requestAnimationFrame(()=>ok()))));
      const trace=await page.evaluate(()=>(window as any).__ifcOpenTrace.stop());
      assert.ok(trace.batches>0);
      assert.ok(trace.phases.some(([name]:[string,number])=>name==="ifc4x3-complete"));
      pixels.add(await page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>canvas.toDataURL()));
      const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
      assert.deepEqual(await readFile(await download.path()),bytes);
      assert.deepEqual(errors,[]);
      console.log(JSON.stringify({release:targets[which]![0],...trace}));
    }finally{await page.close();}
  }
  assert.equal(pixels.size,1);
  await verify();
}finally{await browser.close();await Promise.all(sites.map(site=>closeStaticSite(site.server)));}
