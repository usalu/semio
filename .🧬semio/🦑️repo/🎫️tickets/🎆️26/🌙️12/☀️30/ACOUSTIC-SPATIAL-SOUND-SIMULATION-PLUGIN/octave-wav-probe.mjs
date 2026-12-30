import assert from "node:assert/strict";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, relative, resolve, sep } from "node:path";
import { chromium, firefox, webkit } from "playwright";

const root = resolve(process.argv[2] ?? "../acoustic.semio-tech.com");
const monitorSelector = process.argv[3] ?? '[data-select="monitor"]';
const family = process.env.ACOUSTIC_TEST_BROWSER ?? "chromium";
const launcher = { chromium, firefox, webkit }[family];
assert.ok(launcher);
const mime = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".json": "application/json" };
const server = createServer(async (request, response) => {
  try {
    const url = new URL(request.url, "http://localhost");
    const path = resolve(root, "." + decodeURIComponent(url.pathname === "/" ? "/index.html" : url.pathname));
    const local = relative(root, path);
    if (local === ".." || local.startsWith(".." + sep)) throw new Error("Outside the test site");
    response.setHeader("content-type", mime[extname(path)] ?? "application/octet-stream");
    response.end(await readFile(path));
  } catch {
    response.writeHead(404).end();
  }
});
await new Promise((done) => server.listen(0, "127.0.0.1", done));
let browser;
function pcmDifference(a, b) {
  assert.equal(a.length, b.length);
  assert.equal(a.toString("ascii", 0, 4), "RIFF");
  assert.equal(a.toString("ascii", 8, 12), "WAVE");
  assert.ok(a.subarray(0, 44).equals(b.subarray(0, 44)));
  let sum = 0;
  let max = 0;
  for (let offset = 44; offset < a.length; offset += 2) {
    const delta = Math.abs(a.readInt16LE(offset) - b.readInt16LE(offset));
    sum += delta * delta;
    max = Math.max(max, delta);
  }
  return { max, rms: Math.sqrt(sum / ((a.length - 44) / 2)) };
}
try {
  browser = await launcher.launch(family === "chromium" ? { channel: "chromium", headless: true } : { headless: true });
  const page = await browser.newPage({ locale: "en", acceptDownloads: true });
  await page.goto("http://127.0.0.1:" + server.address().port + "/");
  const monitor = page.locator(monitorSelector);
  const wav = page.locator('[data-action="wav"]');
  const readWave = async () => {
    const [download] = await Promise.all([page.waitForEvent("download", { timeout: 20_000 }), wav.click()]);
    try {
      return await readFile(await download.path());
    } finally {
      await download.delete();
    }
  };
  const neutral = await monitor.inputValue();
  const baseline = await readWave();
  for (const frequency of ["125", "4000", neutral]) {
    await monitor.selectOption(frequency);
    assert.equal(await monitor.inputValue(), frequency);
    const difference = pcmDifference(baseline, await readWave());
    assert.ok(difference.max <= 2 && difference.rms < 0.1, JSON.stringify({ frequency, ...difference }));
  }
  console.log(JSON.stringify({ browser: family, roomWaveUnaffected: true }));
} finally {
  await browser?.close();
  server.close();
}
