import assert from "node:assert/strict";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, relative, resolve, sep } from "node:path";
import { chromium } from "playwright";
import { readLedger, waitLedger } from "./ledger-test-utils.mjs";

const root = resolve(process.argv[2] ?? "../acoustic.semio-tech.com");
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
function difference(reference, actual) {
  assert.equal(reference.length, actual.length);
  assert.equal(reference.toString("ascii", 0, 4), "RIFF");
  assert.equal(reference.toString("ascii", 8, 12), "WAVE");
  assert.equal(reference.readUInt16LE(22), 2);
  assert.equal(reference.readUInt16LE(34), 16);
  assert.ok(reference.subarray(0, 44).equals(actual.subarray(0, 44)));
  let squareSum = 0;
  let max = 0;
  for (let i = 44; i < reference.length; i += 2) {
    const delta = reference.readInt16LE(i) - actual.readInt16LE(i);
    max = Math.max(max, Math.abs(delta));
    squareSum += delta * delta;
  }
  return { max, rms: Math.sqrt(squareSum / ((reference.length - 44) / 2)) };
}
try {
  browser = await chromium.launch({ channel: "chromium", headless: true });
  const page = await browser.newPage({ locale: "en", acceptDownloads: true });
  await page.goto("http://127.0.0.1:" + server.address().port + "/");
  await page.locator('[data-action="add-source"]').click();
  const added = await waitLedger(page, (record) => record?.revision > 0, "two-source room");
  const scope = page.locator('[data-select="audioScope"]');
  const source = page.locator('[data-select="source"]');
  await source.selectOption("1");
  const position = page.locator('[data-path="source.position.x"]');
  await position.fill("3.8");
  await position.dispatchEvent("change");
  await waitLedger(page, (record) => record?.revision > added.revision, "move the second source away from the first");
  assert.equal(await position.inputValue(), "3.8");
  const room = await readLedger(page);
  const wav = page.locator('[data-action="wav"]');
  const exportWave = async () => {
    const [download] = await Promise.all([page.waitForEvent("download", { timeout: 20_000 }), wav.click()]);
    const result = await readFile(await download.path());
    await download.delete();
    return result;
  };
  await source.selectOption("0");
  const first = await exportWave();
  await scope.selectOption("all");
  await page.locator('[data-mix-key="solo-0"]').click();
  const firstSolo = await exportWave();
  assert.ok(difference(first, firstSolo).max <= 2, "Solo and selected source should use the same rendered impulse");
  await page.locator('[data-mix-key="solo-0"]').click();
  await page.locator('[data-mix-key="solo-1"]').click();
  const secondSolo = await exportWave();
  await scope.selectOption("selected");
  await source.selectOption("1");
  const second = await exportWave();
  assert.ok(difference(second, secondSolo).max <= 2, "Solo and selected source should use the same rendered impulse");
  if (first.length === second.length) assert.ok(difference(first, second).rms > 1, "The two sources should render different impulses");
  assert.deepEqual(await readLedger(page), room, "Auditioning and exporting the mix must not edit the room");
  console.log("Both solo WAVs match their selected-source responses");
} finally {
  await browser?.close();
  server.close();
}
