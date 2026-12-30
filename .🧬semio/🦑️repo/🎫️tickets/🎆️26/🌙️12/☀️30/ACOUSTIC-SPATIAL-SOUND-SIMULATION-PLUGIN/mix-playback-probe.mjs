import assert from "node:assert/strict";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, isAbsolute, relative, resolve, sep } from "node:path";

process.env.PLAYWRIGHT_BROWSERS_PATH ??= resolve(".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, webkit } = await import("playwright");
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

function fixture() {
  const rate = 24000;
  const length = rate * 3;
  const pcm = Buffer.alloc(44 + 4 * length);
  pcm.write("RIFF", 0);
  pcm.writeUInt32LE(pcm.length - 8, 4);
  pcm.write("WAVEfmt ", 8);
  pcm.writeUInt32LE(16, 16);
  pcm.writeUInt16LE(1, 20);
  pcm.writeUInt16LE(2, 22);
  pcm.writeUInt32LE(rate, 24);
  pcm.writeUInt32LE(4 * rate, 28);
  pcm.writeUInt16LE(4, 32);
  pcm.writeUInt16LE(16, 34);
  pcm.write("data", 36);
  pcm.writeUInt32LE(4 * length, 40);
  for (let frame = 0; frame < length; frame += 1) {
    const tone = Math.round(6000 * Math.sin((2 * Math.PI * 900 * frame) / rate));
    pcm.writeInt16LE(tone, 46 + 4 * frame);
  }
  return pcm;
}

try {
 const browser = await chromium.launch({channel: "chromium", headless: true});
 try {
  const context = await browser.newContext({locale: "en", viewport: {width: 1280, height: 720}});
        await context.addInitScript(() => {
          const Audio = globalThis.AudioContext ?? globalThis.webkitAudioContext;
          globalThis.AudioContext = class extends Audio {
            createDynamicsCompressor() {
              const compressor = super.createDynamicsCompressor();
              const channels = super.createChannelSplitter(2);
              const muted = super.createGain();
              muted.gain.value = 0;
              muted.connect(this.destination);
              compressor.connect(channels);
              const meters = [0, 1].map((channel) => {
                const analyser = super.createAnalyser();
                analyser.fftSize = 1024;
                channels.connect(analyser, channel);
                analyser.connect(muted);
                return analyser;
              });
              globalThis.measureClipChannels = () => meters.map((meter) => {
                const samples = new Float32Array(meter.fftSize);
                meter.getFloatTimeDomainData(samples);
                return Math.sqrt(samples.reduce((sum, value) => sum + value * value, 0) / samples.length);
              });
              return compressor;
            }
          };
        });
  const page = await context.newPage(), errors = [];
  page.on("pageerror", error => errors.push(error.message));
  await page.goto("http://127.0.0.1:" + server.address().port);
  await page.locator('[data-action="add-source"]').click();
  await page.waitForFunction(() => document.querySelectorAll('[data-select="source"] option').length === 2);
  await page.locator('[data-file="audio"]').setInputFiles({name:"tone.wav",mimeType:"audio/wav",buffer:fixture()});
  await page.locator('[data-clip-loop]').check();
  await page.locator('[data-select="audioScope"]').selectOption("all");
  await page.locator('[data-action="play"]').click();
  const audible = () => page.waitForFunction(() => globalThis.measureClipChannels?.().some(value => value > 0.001), null, {timeout: 30000});
  const silent = () => page.waitForFunction(() => globalThis.measureClipChannels?.().every(value => value < 0.000001), null, {timeout: 30000});
  await audible();
  await page.locator('[data-mix-key="muted-0"]').click();
  await page.locator('[data-mix-key="solo-1"]').click();
  await page.waitForTimeout(350);
  await audible();
  await page.waitForTimeout(200);
  await audible();
  await page.locator('[data-mix-key="muted-1"]').click();
  await silent();
  const position = page.locator('[data-clip-position]');
  const first = Number(await position.inputValue());
  await page.waitForFunction(start => { const p=Number(document.querySelector('[data-clip-position]').value); return Math.abs(p-start)>0.25; }, first, {timeout: 5000});
  await silent();
  await page.locator('[data-mix-key="muted-1"]').click();
  await audible();
  await page.locator('[data-mix-key="muted-1"]').click();
  await silent();
  await page.locator('[data-select="mode"]').selectOption('dry');
  await audible();
  const [left,right] = await page.evaluate(() => globalThis.measureClipChannels());
  assert.ok(right > 0.005 && left < right/100, JSON.stringify({left,right}));
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({browser:'chromium',result:'passed', first, dryLeft:left, dryRight:right}));
  await context.close();
 } finally { await browser.close(); }
} finally { await new Promise(done => server.close(done)); }
