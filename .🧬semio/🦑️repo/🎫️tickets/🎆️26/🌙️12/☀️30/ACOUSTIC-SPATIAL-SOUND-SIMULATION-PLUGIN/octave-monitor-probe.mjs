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
 for(let i=0;i<length;i++)pcm.writeInt16LE(Math.round(1800*(Math.sin(2*Math.PI*250*i/rate)+Math.sin(2*Math.PI*1000*i/rate))),44+2*i);
 return pcm;
}
try {
 const launchers={chromium,webkit,firefox};
 const names=process.env.ACOUSTIC_TEST_BROWSER?[process.env.ACOUSTIC_TEST_BROWSER]:['chromium','webkit'];
 for(const name of names) {
  const type=launchers[name];assert.ok(type);
  const browser=await type.launch(name==='chromium'?{channel:'chromium',headless:true}:{headless:true});
  try {const context=await browser.newContext({locale:'en',viewport:{width:1280,height:720}});
   await context.addInitScript(()=>{
    const Audio=globalThis.AudioContext??globalThis.webkitAudioContext;
    globalThis.AudioContext=class extends Audio {
     createDynamicsCompressor(){const node=super.createDynamicsCompressor(),meter=super.createAnalyser(),mute=super.createGain();meter.fftSize=8192;meter.smoothingTimeConstant=0;mute.gain.value=0;node.connect(meter).connect(mute).connect(this.destination);globalThis.monitorLevels=()=>{const values=new Float32Array(meter.frequencyBinCount);meter.getFloatFrequencyData(values);return [250,1000].map(hz=>values[Math.round(hz*meter.fftSize/this.sampleRate)])};return node}
    };
   });
   const page=await context.newPage(),errors=[];page.setDefaultTimeout(3000);page.on('pageerror',e=>errors.push(e.message));await page.goto('http://127.0.0.1:'+server.address().port+'/');
   await page.locator('[data-file="audio"]').setInputFiles({name:'tones.wav',mimeType:'audio/wav',buffer:tone()});
   await page.locator('[data-clip-loop]').check();await page.locator('[data-select="mode"]').selectOption('dry');
   await page.locator('[data-action="play"]').click();
   await page.waitForFunction(()=>globalThis.monitorLevels?.().every(Number.isFinite));await page.waitForTimeout(300);
   const broadband=await page.evaluate(()=>globalThis.monitorLevels()),position=page.locator('[data-clip-position]'),before=Number(await position.inputValue());
   const monitor=page.locator('[data-select="monitor"]');await monitor.focus();for(let i=0;i<4;i++)await page.keyboard.press('ArrowDown');
   assert.equal(await monitor.inputValue(),'1000');assert.equal(await monitor.evaluate(el=>document.activeElement===el),true);
   await page.waitForTimeout(350);const filtered=await page.evaluate(()=>globalThis.monitorLevels());
   assert.ok((filtered[0]-filtered[1])<(broadband[0]-broadband[1])-10,JSON.stringify({broadband,filtered}));
   assert.notEqual(Number(await position.inputValue()),before,'clip time advances while monitor changes');
   await monitor.selectOption('broadband');await page.waitForTimeout(350);const restored=await page.evaluate(()=>globalThis.monitorLevels());
   assert.ok(Math.abs((restored[0]-restored[1])-(broadband[0]-broadband[1]))<2,JSON.stringify({broadband,restored}));
   for(const mode of ['room','direct']){await page.locator('[data-select="mode"]').selectOption(mode);await monitor.selectOption('1000');await monitor.selectOption('broadband');assert.equal(await page.locator('[data-action="play"]').getAttribute('aria-label'),'Pause')}
   assert.deepEqual(errors,[]);console.log(JSON.stringify({browser:name,broadband,filtered,restored}));await context.close();
  } finally {await browser.close()}
 }
} finally {await new Promise(done=>server.close(done))}
