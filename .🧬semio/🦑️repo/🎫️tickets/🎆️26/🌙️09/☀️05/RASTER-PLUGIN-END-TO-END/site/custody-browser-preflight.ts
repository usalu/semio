import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { chromium, type Browser } from "playwright";
import type { CustodyPreflightV1 } from "./custody-browser-entry.ts";

declare global { interface Window { custodyPreflight: CustodyPreflightV1 } }

const bundle = process.argv[2];
if (!bundle) throw new Error("usage: custody-browser-preflight <bundled-entry.js>");
const script = await readFile(bundle);
const bundleSha256 = createHash("sha256").update(script).digest("hex");
console.log("Custody browser bundle", bundleSha256);
const server = createServer((request, response) => {
  response.setHeader("content-type", request.url?.startsWith("/entry.js") ? "text/javascript" : "text/html");
  response.end(request.url?.startsWith("/entry.js") ? script : '<!doctype html><script type="module" src="/entry.js"></script>');
});
await new Promise<void>(resolve => server.listen(0, "127.0.0.1", resolve));
const address = server.address();
if (!address || typeof address === "string") throw new Error("local server failed");
let browser: Browser | undefined;
try {
  browser = await chromium.launch({ headless: true });
  const context = await browser.newContext();
  const origin = `http://127.0.0.1:${address.port}`;
  const db = `custody-${crypto.randomUUID()}`;
  await context.route("**/*", route => new URL(route.request().url()).origin === origin ? route.continue() : route.abort());
  const open = async () => {
    const page = await context.newPage();
    await page.goto(`${origin}/?db=${db}`);
    await page.waitForFunction(() => Boolean(window.custodyPreflight));
    return page;
  };
  const pages = [await open(), await open()];
  const source = await pages[0]!.evaluate(() => window.custodyPreflight.seed());
  assert.deepEqual(source, { head: [9, 8, 5], previous: [9, 8, 6], proven: [9, 8, 7] });
  const outcomes = await Promise.all(pages.map(page => page.evaluate(async () => {
    try {
      return { ok: true as const, id: await window.custodyPreflight.copy() };
    } catch (error) {
      return { ok: false as const, error: String(error) };
    }
  })));
  const successes = outcomes.filter(row => row.ok);
  const failures = outcomes.filter(row => !row.ok);
  assert.deepEqual(successes.map(row => row.id), [`${db}-copy`], JSON.stringify(outcomes));
  assert.equal(failures.length, 1, JSON.stringify(outcomes));
  assert.match(failures[0]!.error, /^Error: (?:browser-custody\.busy|browser store: conflict)$/u);
  await assert.rejects(pages[1]!.evaluate(() => window.custodyPreflight.copy()), /browser store: conflict/u);
  const fixture = await pages[0]!.evaluate(() => window.custodyPreflight.seedPending());
  const journalPages = await pages[1]!.evaluate(() => window.custodyPreflight.pages());
  assert.ok(journalPages.every(page => page.length <= 2), JSON.stringify(journalPages));
  const journalIds = journalPages.flat();
  assert.equal(new Set(journalIds).size, journalIds.length, JSON.stringify(journalPages));
  assert.deepEqual(journalIds.sort(), [...fixture.pendingIds, fixture.liveId, db + "-source", db + "-copy"].sort());
  const busy = await pages[1]!.evaluate(() => window.custodyPreflight.sweep());
  assert.equal(busy.recovered, fixture.pendingIds.length, JSON.stringify(busy));
  assert.equal(busy.blocked, 1, JSON.stringify(busy));
  assert.ok(busy.holders.includes(busy.liveHolder), JSON.stringify(busy));
  await pages[0]!.close();
  let after = busy;
  for (let attempt=0;attempt<20 && after.holders.includes(after.liveHolder);attempt++) {
    await new Promise(resolve=>setTimeout(resolve,100));
    after=await pages[1]!.evaluate(() => window.custodyPreflight.sweep());
  }
  assert.ok(!after.holders.includes(after.liveHolder), JSON.stringify(after));
  await assert.rejects(pages[1]!.evaluate(() => window.custodyPreflight.copyForged()), /browser store: conflict/u);
  await assert.rejects(pages[1]!.evaluate(() => window.custodyPreflight.copyHeadAsPrevious()), /browser store: conflict/u);
  const previous = await pages[1]!.evaluate(() => window.custodyPreflight.copyPrevious());
  assert.deepEqual(previous, [9, 8, 6]);
  await pages[1]!.evaluate(() => window.custodyPreflight.close());
  await pages[1]!.close();
  const verifier = await open();
  const result = await verifier.evaluate(() => window.custodyPreflight.verify());
  assert.deepEqual(result.archive, [9, 8, 7]);
  assert.deepEqual(result.payload, [1, 3, 5, 7]);
  assert.deepEqual(result.holders, [result.expectedHolder], "only the winning generation holds the blob");
  console.log(JSON.stringify({ outcome: "passed", bundleSha256, source, previous, results: outcomes, journalPages, busy, after, ...result }));
  await context.close();
} finally {
  try {
    await browser?.close();
  } finally {
    await new Promise<void>((resolve, reject) => server.close(error => error ? reject(error) : resolve()));
  }
}
