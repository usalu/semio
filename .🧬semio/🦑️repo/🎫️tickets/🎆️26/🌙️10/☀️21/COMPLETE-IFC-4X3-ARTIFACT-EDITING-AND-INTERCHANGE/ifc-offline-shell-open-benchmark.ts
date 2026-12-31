/** ⏱️ Measures cold open cost while the verified cache prepares in the background. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const [oldPath,oldPin,nextPath,nextPin]=process.argv.slice(2);
assert.ok(oldPath&&oldPin&&nextPath&&nextPin);
const candidates=[{path:oldPath,pin:oldPin},{path:nextPath,pin:nextPin}];
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official-cert/Infra-Landscaping.ifc");
const source=await readFile(fixture);
const sha256=(bytes:Buffer)=>createHash("sha256").update(bytes).digest("hex");
assert.equal(sha256(source),"378f25564c4fc969225370e322e8ec0d16ce52239e68dd5572e4681879e33fca");
await Promise.all(candidates.map(candidate=>readPinnedStandaloneIfcSite(candidate.path,candidate.pin)));
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const servers=await Promise.all(candidates.map(candidate=>serveStaticSite(candidate.path)));
const browser=await chromium.launch();
const timings:[number[],number[]]=[[],[]];
try{
  for(const candidate of [0,1,1,0,0,1] as const){
    const context=await browser.newContext({viewport:{width:1100,height:875},acceptDownloads:true});
    try{
      const page=await context.newPage();
      page.setDefaultTimeout(45000);
      await page.goto(servers[candidate]!.origin);
      const selection=performance.now();
      await page.locator("#language").selectOption("en");
      await page.locator("#editor").waitFor({state:"visible"});
      const activationMs=performance.now()-selection;
      const start=performance.now();
      await page.locator("#file").setInputFiles(fixture);
      await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.startsWith("Ready")&&document.querySelector("#frame-controls")?.hasAttribute("hidden")&&!(document.querySelector("#download-preview") as HTMLButtonElement)?.disabled);
      await page.evaluate(()=>new Promise<void>(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve()))));
      const openMs=Math.round(performance.now()-start);
      const controlled=await page.evaluate(()=>!!navigator.serviceWorker?.controller);
      const [asset]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
      assert.deepEqual(await readFile(await asset.path()),source);
      timings[candidate].push(openMs);
      console.log(JSON.stringify({candidate,activationMs:Math.round(activationMs),openMs,controlled,nativeBytes:source.length}));
    }finally{await context.close();}
  }
  const median=(values:number[])=>[...values].sort((a,b)=>a-b)[1];
  console.log(JSON.stringify({browser:browser.version(),pins:[oldPin,nextPin],medianOpenMs:timings.map(median),exactNativeBytes:true}));
}finally{
  await browser.close();
  await Promise.all(servers.map(({server})=>closeStaticSite(server)));
}
