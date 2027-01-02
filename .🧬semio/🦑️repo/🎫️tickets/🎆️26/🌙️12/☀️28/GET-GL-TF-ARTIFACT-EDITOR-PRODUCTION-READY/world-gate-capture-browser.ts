import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import { chromium } from "playwright";

const entry=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/GET-GL-TF-ARTIFACT-EDITOR-PRODUCTION-READY/world-gate-capture-entry.ts");
const inputs=[
  resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🛑️pick-gate/🟦️.ts"),
  resolve("🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/🎬️canvas/🛑️events/🟦️.ts"),
  entry,
];
const hashes=()=>inputs.map(path=>createHash("sha256").update(readFileSync(path)).digest("hex"));
const beforeHashes=hashes();
const bundle=await Bun.build({entrypoints:[entry],target:"browser",plugins:[{name:"three-port",setup(builder){
  builder.onResolve({filter:/^@semio-tech\/ui\/elements\/Ports$/},({path})=>({path,namespace:"three-port"}));
  builder.onLoad({filter:/.*/,namespace:"three-port"},()=>({resolveDir:process.cwd(),contents:"import * as three from 'three'; export const sceneHostPort={three};"}));
}}]});
assert.ok(bundle.success,bundle.logs.join("\n"));assert.deepEqual(hashes(),beforeHashes);const code=await bundle.outputs[0]!.text();
const browser=await chromium.launch({headless:true,channel:existsSync(chromium.executablePath())?undefined:"chrome"});
try {
  const page=await browser.newPage({viewport:{width:400,height:300}});const errors:string[]=[];page.on("pageerror",error=>errors.push(error.message));
  await page.route("https://world-gate.test/**",r=>r.fulfill({contentType:r.request().url().endsWith("app.js")?"text/javascript":"text/html",body:r.request().url().endsWith("app.js")?code:'<style>body{margin:0} #source{width:300px;height:200px;touch-action:none}</style><div id="source"></div><script type="module" src="/app.js"></script>'}));
  await page.goto("https://world-gate.test/");await page.waitForFunction(()=>Boolean((window as any).captureHarness),undefined,{timeout:8000});
  await page.mouse.move(150,100);await page.mouse.down();
  const before=await page.evaluate(()=>({calls:[...(window as any).captureHarness.calls],captured:(window as any).captureHarness.captured()}));
  assert.equal(before.captured,1);assert.ok(before.calls.includes("down"));
  await page.evaluate(()=>(window as any).captureHarness.setPhase("pending"));await page.mouse.move(151,100);
  await page.waitForFunction(()=>(window as any).captureHarness.releases()===1,undefined,{timeout:4000});
  await page.evaluate(()=>(window as any).captureHarness.setPhase("ready"));
  await page.mouse.move(152,100);
  await page.waitForFunction(()=>(window as any).captureHarness.captured()===0,undefined,{timeout:4000});
  await page.evaluate(()=>new Promise<void>(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve())))));
  await page.mouse.up();
  const after=await page.evaluate(()=>({calls:[...(window as any).captureHarness.calls],captured:(window as any).captureHarness.captured(),releases:(window as any).captureHarness.releases()}));
  assert.equal(after.releases,1);assert.equal(after.captured,0);assert.ok(after.calls.includes("lost"));assert.ok(!after.calls.includes("up"));assert.ok(!after.calls.includes("click"));
  await page.mouse.down();await page.mouse.up();
  const final=await page.evaluate(()=>[...(window as any).captureHarness.calls]);
  assert.equal(final.filter((x:string)=>x==="down").length,2);assert.equal(final.filter((x:string)=>x==="click").length,1);assert.deepEqual(errors,[]);
  assert.deepEqual(hashes(),beforeHashes);console.log(JSON.stringify({before,after,final,errors,sourceHashes:beforeHashes}));
} finally { await browser.close(); }
