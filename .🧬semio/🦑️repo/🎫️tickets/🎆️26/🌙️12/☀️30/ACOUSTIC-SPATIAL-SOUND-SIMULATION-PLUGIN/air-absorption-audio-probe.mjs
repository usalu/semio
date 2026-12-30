import { readLedger, waitLedger } from "./ledger-test-utils.mjs";
import assert from "node:assert/strict";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, isAbsolute, relative, resolve, sep } from "node:path";

process.env.PLAYWRIGHT_BROWSERS_PATH ??= resolve(".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, webkit, firefox } = await import("playwright");
const root = resolve(process.argv[2] ?? "✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic");
const server = createServer(async (req, res) => {
  try {
    const path = resolve(root, "." + decodeURIComponent(new URL(req.url, "http://localhost").pathname));
    const name = relative(root, path);
    if (name === ".." || name.startsWith(".." + sep) || isAbsolute(name)) throw new Error("Invalid path");
    const file = name ? path : resolve(root, "index.html");
    res.setHeader("Content-Type", { ".html": "text/html", ".mjs": "text/javascript", ".js": "text/javascript", ".css": "text/css" }[extname(file)] ?? "application/octet-stream");
    res.end(await readFile(file));
  } catch {
    res.statusCode = 404;
    res.end();
  }
});
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));

function tone() {
 const rate=48000, length=rate*3, pcm=Buffer.alloc(44+2*length);
 pcm.write('RIFF',0);pcm.writeUInt32LE(pcm.length-8,4);pcm.write('WAVEfmt ',8);pcm.writeUInt32LE(16,16);pcm.writeUInt16LE(1,20);pcm.writeUInt16LE(1,22);pcm.writeUInt32LE(rate,24);pcm.writeUInt32LE(rate*2,28);pcm.writeUInt16LE(2,32);pcm.writeUInt16LE(16,34);pcm.write('data',36);pcm.writeUInt32LE(2*length,40);
 for(let i=0;i<length;i++)pcm.writeInt16LE(Math.round(1800*(Math.sin(2*Math.PI*250*i/rate)+Math.sin(2*Math.PI*4000*i/rate))),44+2*i);
 return pcm;
}
try {
 const launchers={chromium,webkit,firefox};
 const names=process.env.ACOUSTIC_TEST_BROWSER?[process.env.ACOUSTIC_TEST_BROWSER]:['chromium','webkit'];
 for(const name of names) {
  const type=launchers[name];assert.ok(type);
  const options = name === "chromium" ? { channel: "chromium", headless: true } : { headless: true };
  if (name === "firefox" && process.argv[3]) options.env = { ...process.env, CFFIXED_USER_HOME: resolve(process.argv[3]) };
  const browser = await type.launch(options);
  try {const context=await browser.newContext({locale:'en',viewport:{width:1280,height:720}});
   await context.addInitScript(()=>{
    const Audio=globalThis.AudioContext??globalThis.webkitAudioContext;
    const Offline=globalThis.OfflineAudioContext??globalThis.webkitOfflineAudioContext;
    globalThis.airProbeRenders = [];
    globalThis.OfflineAudioContext = class extends Offline {
      async startRendering() {
        const response = await super.startRendering();
        const channel = response.getChannelData(0);
        const peak = channel.reduce((value, frame) => Math.max(value, Math.abs(frame)), 0);
        globalThis.airProbeRenders.push({ frames:response.length, sampleRate:response.sampleRate, peak });
        return response;
      }
    };
    globalThis.liveAcousticStarts = 0;
    globalThis.AudioContext=class extends Audio {
     createBufferSource() {
      const source = super.createBufferSource();
      const start = source.start.bind(source);
      source.start = (...args) => { globalThis.liveAcousticStarts++; return start(...args); };
      return source;
     }
     createDynamicsCompressor(){const node=super.createDynamicsCompressor(),meter=super.createAnalyser(),mute=super.createGain();meter.fftSize=8192;meter.smoothingTimeConstant=0;mute.gain.value=0;node.connect(meter).connect(mute).connect(this.destination);globalThis.monitorLevels=()=>{const values=new Float32Array(meter.frequencyBinCount);meter.getFloatFrequencyData(values);return [250,4000].map(hz=>values[Math.round(hz*meter.fftSize/this.sampleRate)])};return node}
    };
   });
   const page = await context.newPage(), errors = [];
   page.on('pageerror', e => errors.push(e.message));
   await page.goto('http://127.0.0.1:' + server.address().port + '/');
   const diagnostics = (phase) => page.evaluate(phase => ({
     phase, mode: document.querySelector('[data-select="mode"]')?.value,
     position: document.querySelector('[data-clip-position]')?.value,
     audio: globalThis.monitorLevels?.(), starts: globalThis.liveAcousticStarts,
     renders: globalThis.airProbeRenders, notices: [...document.querySelectorAll('[role="status"]')].map(e=>e.textContent),
   }), phase).then(state => console.log(JSON.stringify(state)));
   const edit = async (path, value) => {
     const before = await readLedger(page);
     const input = page.locator('[data-path="' + path + '"]');
     await input.fill(String(value));
     await input.dispatchEvent("change");
     await waitLedger(page, record => record?.revision > (before?.revision ?? 0), path);
   };
   await edit("room.width", 100);
   await edit("receiver.position.x", 92);
   await edit("room.relativeHumidity", 70.5);
   await page.locator('[data-file="audio"]').setInputFiles({name:"air-test-tones.wav",mimeType:"audio/wav",buffer:tone()});
   await page.locator('[data-action="clear-audio"]').waitFor();
   await page.locator('[data-clip-loop]').check();
   await page.locator('[data-select="mode"]').selectOption("direct");
   await page.locator('[data-action="play"]').click();
   await page.waitForFunction(() => {
     const position = Number(document.querySelector('[data-clip-position]').value);
     return position >= 0.9 && globalThis.monitorLevels?.().every(Number.isFinite);
   }, null, { timeout: 8500 }).catch(async error => { await diagnostics("baseline"); throw error; });
   const level = () => page.evaluate(() => {
     const [low, high] = globalThis.monitorLevels();
     return high - low;
   });
   const baseline = await level();
   assert.ok(Number.isFinite(baseline));
   const toggle = page.locator("[data-air-absorption]");
   const setAir = async (value) => {
     const before = await readLedger(page);
     await toggle.setChecked(value);
     await waitLedger(page, record => record?.revision > (before?.revision ?? 0) && record.events.at(-1)?.event?.change?.airAbsorption === value, "air filter");
   };
   await setAir(true);
   await page.waitForFunction((baseline) => {
     const [low, high] = globalThis.monitorLevels();
     const difference = baseline - (high - low);
     return Number.isFinite(difference) && difference > 0.9 && difference < 2.8;
   }, baseline, { timeout: 8500 }).catch(async error => { await diagnostics("filter change"); throw error; });
   const readingPosition = await page.locator('[data-clip-position]').inputValue();
   await page.waitForFunction((before) => Math.abs(Number(document.querySelector('[data-clip-position]').value) - before) > 0.3, Number(readingPosition));
   const filtered = await level();
   assert.ok(baseline - filtered > 0.9 && baseline - filtered < 2.8, JSON.stringify({baseline, filtered}));
   await setAir(false);
   await page.waitForFunction((baseline) => {
     const [low, high] = globalThis.monitorLevels();
     return Math.abs(baseline - (high - low)) < 0.15;
   }, baseline, { timeout: 15000 });
   assert.equal(await page.evaluate(() => globalThis.liveAcousticStarts), 1);
   assert.deepEqual(errors, []);
   console.log(JSON.stringify({browser:name, relativeHighFrequencyLossDb:baseline-filtered, clipKeptPlaying:true}));
   await context.close();
  } finally { await browser.close(); }
 }
} finally { await new Promise(done => server.close(done)); }
