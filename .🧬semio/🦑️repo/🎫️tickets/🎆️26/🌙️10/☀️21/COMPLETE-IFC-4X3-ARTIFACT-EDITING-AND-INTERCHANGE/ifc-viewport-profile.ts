/** ⏱️ Profiles exact standalone IFC preview code with byte-checked source locations. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {SourceMap} from "node:module";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

const [candidate,pin]=process.argv.slice(2);
assert.match(pin??"",/^[a-f0-9]{64}$/u);
const site=resolve(candidate!);
const inventory=()=>inspectStandaloneIfcPages(site);
assert.equal((await inventory()).sha256,pin);
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const fixture=resolve(root,"🧪️fixtures/official-cert/Infra-Landscaping.ifc");
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
assert.equal(hash(await Bun.file(fixture).bytes()),"378f25564c4fc969225370e322e8ec0d16ce52239e68dd5572e4681879e33fca");
const worker=await Bun.file(resolve(site,"edition-worker.js")).bytes();
const app=await Bun.file(resolve(site,"app.js")).text();
const bundle=await Bun.build({entrypoints:[resolve(root,"🧪️prototype/app.ts")],target:"browser",naming:"app.js",minify:true,
  define:{IFC_WORKER_VERSION:JSON.stringify(hash(worker).slice(0,16))},sourcemap:"external"});
assert.ok(bundle.success,bundle.logs.join("\n"));
const data=await bundle.outputs[0]!.text();
assert.equal(data.slice(0,data.lastIndexOf("\n//# debugId=")),app);
const map=new SourceMap(await bundle.outputs[1]!.json());
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);

type Node={id:number;children?:number[];callFrame:{url:string;functionName:string;lineNumber:number;columnNumber:number}};
type Profile={nodes:Node[];samples:number[];timeDeltas:number[]};
function summarize(profile:Profile) {
  const parent=new Map<number,number>(),frames=new Map<number,string>();
  for(const node of profile.nodes) {
    for(const child of node.children??[]) parent.set(child,node.id);
    const f=node.callFrame;
    const source=f.url.includes("/app.js")?map.findEntry(f.lineNumber,f.columnNumber):undefined;
    const path=source?.originalSource?.split("/").slice(-2).join("/");
    frames.set(node.id,path&&source?path+":"+(source.originalLine+1):f.functionName||"unknown");
  }
  const leaf=new Map<string,number>(),stacks=new Map<string,number>();
  for(const [index,id] of profile.samples.entries()) {
    const delta=profile.timeDeltas[index]!,label=frames.get(id)!;
    leaf.set(label,(leaf.get(label)??0)+delta);
    const unique=new Set<string>();
    for(let node:number|undefined=id;node!==undefined;node=parent.get(node)) unique.add(frames.get(node)!);
    for(const frame of unique) stacks.set(frame,(stacks.get(frame)??0)+delta);
  }
  const ranked=(value:Map<string,number>,cap:number)=>[...value].sort((a,b)=>b[1]-a[1]).slice(0,cap).map(([name,n])=>[name,Math.round(n/1000)]);
  return {samples:profile.samples.length,leaf:ranked(leaf,18),inclusiveApp:ranked(new Map([...stacks].filter(([name])=>name.includes(".ts:"))),28)};
}

const {origin,server}=await serveStaticSite(site);
const browser=await chromium.launch();
try {
  for(let trial=1;trial<=3;trial++) {
    const page=await browser.newPage({viewport:{width:1280,height:900}});
    try {
      await page.goto(origin);
      await page.locator("#language").selectOption("en");
      await page.locator("#editor").waitFor({state:"visible"});
      const cdp=await page.context().newCDPSession(page);
      await cdp.send("Profiler.enable");
      await cdp.send("Profiler.setSamplingInterval",{interval:200});
      const stable=async()=>{
        await page.evaluate(()=>new Promise<void>(done=>requestAnimationFrame(()=>requestAnimationFrame(()=>done()))));
        await page.waitForFunction(()=>document.querySelector("#frame-controls")?.hasAttribute("hidden")&&!(document.querySelector("#download-preview") as HTMLButtonElement)?.disabled);
      };
      const measure=async(work:()=>Promise<void>)=>{
        await cdp.send("Profiler.start");
        const start=performance.now();
        await work();
        const ms=Math.round(performance.now()-start);
        const {profile}=await cdp.send("Profiler.stop");
        return {ms,...summarize(profile as Profile)};
      };
      const opening=await measure(async()=>{
        await page.locator("#file").setInputFiles(fixture);
        await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.startsWith("Ready"));
        await stable();
      });
      const orbit=await measure(async()=>{
        await page.locator("#right").click();
        await stable();
      });
      const pixels=await page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>{
        const data=canvas.getContext("2d")!.getImageData(0,0,canvas.width,canvas.height).data;
        let opaque=0;
        for(let i=3;i<data.length;i+=4) if(data[i])opaque++;
        return opaque;
      });
      assert.ok(pixels>20000);
      console.log(JSON.stringify({trial,opening,orbit,pixels}));
    } finally {await page.close();}
  }
  assert.equal((await inventory()).sha256,pin);
  console.log(JSON.stringify({inventory:pin,appSha256:hash(Buffer.from(app)),browser:browser.version()}));
} finally {await browser.close();await closeStaticSite(server);}
