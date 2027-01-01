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
  for (const [family, launcher] of Object.entries({ chromium, webkit })) {
    const browser = await launcher.launch(family === "chromium" ? { channel: "chromium", headless: true } : { headless: true });
    try {
      for (const locale of ["en", "de"]) {
        const context = await browser.newContext({ locale, viewport: { width: locale === "en" ? 1280 : 320, height: 720 } });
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
        const page = await context.newPage();
        const errors = [];
        page.on("pageerror", (error) => errors.push(error.message));
        await page.goto("http://127.0.0.1:" + server.address().port);
        const chooser = page.waitForEvent("filechooser");
        await page.locator('[data-action="import-audio"]').press("Enter");
        await (await chooser).setFiles({ name: "test-pulses.wav", mimeType: "audio/wav", buffer: fixture() });
        await page.locator('[data-select="mode"]').selectOption("dry");
        const position = page.locator("[data-clip-position]");
        const play = page.locator('[data-action="play"]');
        const stop = page.locator('[data-action="clip-stop"]');
        const clear = page.locator('[data-action="clear-audio"]');
        const seek = (seconds) => position.evaluate((input, value) => {
          input.value = value;
          input.dispatchEvent(new Event("change", { bubbles: true }));
        }, seconds);
        const waitPosition = (bound, above = true) => page.waitForFunction(({ bound, above }) => {
          const value = Number(document.querySelector("[data-clip-position]").value);
          return above ? value > bound : value < bound;
        }, { bound, above });
        await position.waitFor();
        assert.equal(await position.getAttribute("max"), "3");
        assert.equal(await page.locator("[data-clip-loop]").isChecked(), false);
        await seek(1.2);
        await position.focus();
        await page.keyboard.press("ArrowRight");
        assert.equal(Number(await position.inputValue()), 1.3);
        await play.click();
        await waitPosition(1.5);
        const [left, right] = await page.evaluate(() => globalThis.measureClipChannels());
        assert.ok(right > 0.005 && left < right / 100, 'dry clip preserves a right-only signal: ' + JSON.stringify({ left, right }));
        assert.equal(await play.getAttribute("aria-label"), locale === "en" ? "Pause" : "Pausieren");
        await play.click();
        const paused = Number(await position.inputValue());
        assert.ok(paused >= 1.5 && paused < 3);
        await page.waitForTimeout(240);
        assert.equal(Number(await position.inputValue()), paused);
        await play.click();
        await waitPosition(paused);
        await seek(0.5);
        await waitPosition(1.2, false);
        await stop.click();
        assert.equal(Number(await position.inputValue()), 0);
        await page.locator("[data-clip-loop]").check();
        await seek(2.9);
        await play.click();
        await waitPosition(0.7, false);
        await stop.click();
        assert.equal(Number(await position.inputValue()), 0);
        await page.locator("[data-clip-loop]").uncheck();
        await page.locator('[data-select="mode"]').selectOption("room");
        await seek(2.8);
        await play.click();
        await page.waitForFunction(() => Number(document.querySelector("[data-clip-position]").value) === 3);
        await page.waitForFunction(() => document.querySelector('[data-action="play"]').textContent === "▶");
        await play.click();
        await page.waitForFunction(() => {
          const value = Number(document.querySelector("[data-clip-position]").value);
          return value > 0.1 && value < 1;

        });
        await page.waitForFunction(() => globalThis.measureClipChannels().every((rms) => rms > 0.001));
        await page.locator('[data-select="mode"]').selectOption("dry");
        await page.waitForFunction(() => {
          const [left, right] = globalThis.measureClipChannels();
          return right > 0.005 && left < right / 100;
        });

        await stop.click();
        await clear.click();
        assert.equal(await position.count(), 0);
        assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth + 1), true);
        assert.deepEqual(errors, []);
        console.log(JSON.stringify({ family, locale, passed: true }));
        await context.close();
      }
    } finally { await browser.close(); }
  }
} finally { await new Promise((done) => server.close(done)); }
