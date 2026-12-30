/** ⏱️ Compares complete Infra-Landscaping previews across the exact terrain change. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";

const generated=resolve(import.meta.dirname,"🗑️generated");
const source=resolve(root,"🧪️fixtures/official-cert/Infra-Landscaping.ifc");
const bytes=await readFile(source);
const digest=(buf:Uint8Array)=>createHash("sha256").update(buf).digest("hex");
assert.equal(digest(bytes),"378f25564c4fc969225370e322e8ec0d16ce52239e68dd5572e4681879e33fca");
const builds=[
  {name:"R307",path:resolve(generated,"r307-a"),pin:"ce067c1e10b03f9ebf0f14d64f9b028b17faf93db70ac8302e339e4e99671d8f"},
  {name:"R308",path:resolve(generated,"r308-a"),pin:"d105cc67c6beb68cb13dfc9d7da8470aff3627deb71e724eebb102fe0aea9ba4"},
];
const verify=async()=>{
  for(const build of builds) assert.equal((await inspectStandaloneIfcPages(build.path)).sha256,build.pin);
};
await verify();
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
const servers=await Promise.all(builds.map(build=>serveStaticSite(build.path)));
const browser=await chromium.launch();
const rows:{name:string;elapsed:number;raster:string;diagnostics:string|null}[]=[];

try {
  for(const index of [0,1,1,0,0,1]){
    const page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true});
    try {
      await page.goto(servers[index].origin);
      await page.locator("#language").selectOption("en");
      await page.locator("#editor").waitFor();
      const start=performance.now();
      await page.locator("#file").setInputFiles(source);
      await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.startsWith("Ready")&&
        document.querySelector("#frame-controls")?.hasAttribute("hidden")&&document.querySelector("#download-preview")?.matches(":enabled"));
      const elapsed=performance.now()-start;
      const png=await page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>canvas.toDataURL());
      const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
      assert.deepEqual(await readFile(await download.path()),bytes);
      await page.locator("#diagnostics summary").click();
      const diagnostics=await page.locator("#diagnostic-rows").textContent();
      const row={name:builds[index].name,elapsed,raster:digest(Buffer.from(png)),diagnostics};
      rows.push(row);
      console.log(JSON.stringify({name:row.name,elapsed,raster:row.raster}));
    } finally {await page.close();}
  }
  assert.equal(new Set(rows.map(row=>row.raster)).size,1,"Final Infra-Landscaping PNG changed");
  assert.equal(new Set(rows.map(row=>row.diagnostics)).size,1,"Infra-Landscaping diagnostic set changed");
  const medians=Object.fromEntries(builds.map(({name})=>[name,rows.filter(row=>row.name===name).map(row=>row.elapsed).sort((a,b)=>a-b)[1]]));
  await verify();
  console.log(JSON.stringify({browser:browser.version(),fixture:digest(bytes),medians,exactNative:true,identicalRaster:true,identicalDiagnostics:true}));
} finally {
  await browser.close();
  await Promise.all(servers.map(({server})=>closeStaticSite(server)));
}
