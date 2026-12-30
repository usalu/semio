import { readLedger, waitLedger } from "./ledger-test-utils.mjs";
import { createServer } from "node:http";
import { readFile, mkdir, mkdtemp, rm } from "node:fs/promises";
import { resolve, relative, isAbsolute, extname, sep } from "node:path";
import assert from "node:assert/strict";
import { chromium, firefox, webkit } from "playwright";
process.env.PLAYWRIGHT_BROWSERS_PATH ??= resolve(process.cwd(), ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
function pcmDifference(reference, actual) {
  assert.equal(reference.length, actual.length, "WAV lengths differ");
  assert.ok(reference.length >= 44 && (reference.length - 44) % 2 === 0, "Invalid PCM length");
  for (const [offset, marker] of [[0,"RIFF"],[8,"WAVE"],[12,"fmt "],[36,"data"]]) {
    assert.equal(reference.toString("ascii",offset,offset+4),marker);
    assert.equal(actual.toString("ascii",offset,offset+4),marker);
  }
  assert.equal(reference.readUInt16LE(20),1);
  assert.equal(reference.readUInt16LE(34),16);
  assert.equal(reference.readUInt32LE(40),reference.length-44);
  assert.ok(reference.subarray(0,44).equals(actual.subarray(0,44)), "WAV format differs");
  let max=0, sum=0;
  const samples=(reference.length-44)/2;
  for(let offset=44;offset<reference.length;offset+=2){const delta=reference.readInt16LE(offset)-actual.readInt16LE(offset);max=Math.max(max,Math.abs(delta));sum+=delta*delta}
  return {max,rms:Math.sqrt(sum/samples)};
}
const built = process.argv[2];
const browserName = process.env.ACOUSTIC_TEST_BROWSER ?? "chromium";
const browserType = { chromium, firefox, webkit }[browserName];
if (!browserType) throw new Error("Unknown Acoustic test browser: " + browserName);

const root = resolve(process.cwd(), built ?? "✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic");
const server = createServer(async (req, res) => {
  try {
    const path = resolve(root, "." + decodeURIComponent(new URL(req.url, "http://localhost").pathname));
    const name = relative(root, path);
    if (name === ".." || name.startsWith(".." + sep) || isAbsolute(name)) throw Error("Invalid path");
    const file = name ? path : resolve(root, "index.html");
    res.setHeader("Content-Type", { ".html": "text/html", ".mjs": "text/javascript", ".js": "text/javascript", ".css": "text/css", ".json": "application/json" }[extname(file)] || "application/octet-stream");
    res.end(await readFile(file));
  } catch {
    res.statusCode = 404;
    res.end();
  }
});
await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
try {
 const browser=await chromium.launch({channel:'chromium',headless:true});
 try {
  for (let attempt=0;attempt<12;attempt++) {
  const context=await browser.newContext({locale:'en-US'});
  await context.addInitScript(()=>{
   const Offline=globalThis.OfflineAudioContext;
   globalThis.diagnosticRenders=[];
   globalThis.OfflineAudioContext=class extends Offline {
    constructor(...args){super(...args);this.diagnosticNodes=[]}
    createPanner(){const node=super.createPanner();this.diagnosticNodes.push(['panner',node]);return node}
    createGain(){const node=super.createGain();this.diagnosticNodes.push(['gain',node]);return node}
    createDelay(...args){const node=super.createDelay(...args);this.diagnosticNodes.push(['delay',node]);return node}
    createBiquadFilter(){const node=super.createBiquadFilter();this.diagnosticNodes.push(['filter',node]);return node}
    startRendering(){globalThis.diagnosticRenders.push(this.diagnosticNodes.map(([type,n])=>type==='panner'?[type,n.positionX.value,n.positionY.value,n.positionZ.value,n.panningModel]:type==='gain'?[type,n.gain.value]:type==='delay'?[type,n.delayTime.value]:[type,n.type,n.frequency.value,n.Q.value,n.gain.value]));return super.startRendering()}
   };
  });
  const page=await context.newPage(),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto('http://127.0.0.1:'+server.address().port+'/');
  await page.locator('[data-path="room.width"]').fill('7');await page.locator('[data-path="room.width"]').dispatchEvent('change');
  await waitLedger(page,r=>r?.revision>=1,'width');await page.reload();
  await page.locator('[data-action="reference-capture"]').click();
  async function wave(label){
   const [file]=await Promise.all([page.waitForEvent('download'),page.locator('[data-action="wav"]').click()]);
   const bytes=Buffer.concat(await (await file.createReadStream()).toArray());
   const meta=await page.evaluate(()=>({render:globalThis.diagnosticRenders.at(-1),reference:document.querySelector('[data-action="audition-reference"]').getAttribute('aria-pressed'),current:document.querySelector('[data-action="audition-current"]').getAttribute('aria-pressed'),heading:document.querySelector('[data-path="receiver.heading"]').value}));
   return {label,bytes,meta};
  }
  const samples=[];
  for(let i=0;i<1;i++)samples.push(await wave('baseline-'+i));
  await page.locator('[data-path="receiver.heading"]').fill('90');await page.locator('[data-path="receiver.heading"]').dispatchEvent('change');
  await waitLedger(page,r=>r?.events.at(-1)?.event?.change?.heading===90,'heading');
  samples.push(await wave('turned'));
  await page.locator('[data-action="audition-reference"]').click();
  for(let i=0;i<2;i++)samples.push(await wave('reference-'+i));
  const baseline=samples[0];
  for(const sample of samples)console.log(JSON.stringify({attempt,label:sample.label,difference:pcmDifference(baseline.bytes,sample.bytes),versusTurned:pcmDifference(samples[1].bytes,sample.bytes),sameNodes:JSON.stringify(baseline.meta.render)===JSON.stringify(sample.meta.render),reference:sample.meta.reference,current:sample.meta.current,heading:sample.meta.heading,panners:sample.meta.render.filter(n=>n[0]==='panner').slice(0,2)}));
  assert.deepEqual(errors,[]);await context.close();
  }
 } finally {await browser.close()}
} finally {await new Promise(done=>server.close(done))}
