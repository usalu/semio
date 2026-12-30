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
 const name = process.env.ACOUSTIC_TEST_BROWSER ?? "chromium";
 const launcher = { chromium, webkit, firefox }[name];
 assert.ok(launcher);
 const options = name === "chromium" ? { channel: "chromium", headless: true } : { headless: true };
 if (name === "firefox" && process.argv[3]) options.env = { ...process.env, CFFIXED_USER_HOME: resolve(process.argv[3]) };
 const browser = await launcher.launch(options);
 try {
  const context = await browser.newContext({locale: "en", viewport: {width: 1280, height: 720}});
        await context.addInitScript(() => {
          const Audio = globalThis.AudioContext ?? globalThis.webkitAudioContext;
          globalThis.liveAcousticStarts = 0;
          globalThis.AudioContext = class extends Audio {
            createBufferSource() {
              const source = super.createBufferSource();
              const start = source.start.bind(source);
              source.start = (...args) => { globalThis.liveAcousticStarts++; return start(...args); };
              return source;
            }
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
  const checkpoint = async (label) => console.log(label, await page.evaluate(() => ({ level: globalThis.measureClipChannels?.(), position: document.querySelector("[data-clip-position]")?.value, mode: document.querySelector('[data-select="mode"]')?.value, status: document.querySelector("[role=status]")?.textContent })));
  await page.goto("http://127.0.0.1:" + server.address().port);
  const pattern = page.locator('[data-select="sourceDirectivity"]');
  const heading = page.locator('[data-path="source.heading"]');
  const selectHeading = async (value) => {
    const before = await readLedger(page);
    await heading.fill(String(value));
    await heading.dispatchEvent("change");
    await waitLedger(page, record => record?.revision > (before?.revision ?? 0), "source orientation");
  };
  await pattern.selectOption("cardioid");
  await waitLedger(page, record => record?.events.at(-1)?.event?.change?.directivity === "cardioid", "radiation pattern");
  await selectHeading(90);
  await page.locator('[data-select="mode"]').selectOption("direct");
  await page.locator('[data-file="audio"]').setInputFiles({ name: "test-tone.wav", mimeType: "audio/wav", buffer: fixture() });
  await page.locator('[data-clip-loop]').check();
  await page.locator('[data-action="play"]').click();
  const level = () => page.evaluate(() => Math.hypot(...globalThis.measureClipChannels()));
  await page.waitForFunction(() => Math.hypot(...(globalThis.measureClipChannels?.() ?? [])) > 0.003, null, { timeout: 12000 }).catch(async error => { await checkpoint("Forward timeout"); throw error; });
  const position = page.locator('[data-clip-position]');
  await page.waitForFunction(() => Number(document.querySelector('[data-clip-position]').value) >= 0.3);
  const forward = await level();
  const start = Number(await position.inputValue());
  await selectHeading(-90);
  await page.waitForFunction(before => {
    const value = Math.hypot(...(globalThis.measureClipChannels?.() ?? [])) / before;
    return value > 0.007 && value < 0.014;
  }, forward, { timeout: 8000 }).catch(async error => { await checkpoint("Rear timeout"); throw error; });
  const transitioned = Number(await position.inputValue());
  await page.waitForFunction(before => {
    const position = Number(document.querySelector('[data-clip-position]').value);
    return Math.abs(position - before) > 0.25;
  }, transitioned);
  const rear = await level();
  const attenuation = 20 * Math.log10(forward / rear);
  assert.ok(Math.abs(attenuation - 40) <= 1, JSON.stringify({ forward, rear, attenuation, start, transitioned }));
  assert.equal(await page.evaluate(() => globalThis.liveAcousticStarts), 1);
  await selectHeading(90);
  await page.waitForFunction(before => Math.hypot(...globalThis.measureClipChannels()) / before > 0.9, forward, { timeout: 30000 });
  assert.equal(await page.evaluate(() => globalThis.liveAcousticStarts), 1);
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ browser: name, forward, rear, attenuation, clipKeptPlaying: true }));
  await context.close();
 } finally { await browser.close(); }
} finally { await new Promise(done => server.close(done)); }
