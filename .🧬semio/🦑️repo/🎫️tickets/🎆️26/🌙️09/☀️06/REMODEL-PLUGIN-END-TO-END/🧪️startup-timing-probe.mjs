/** ⏱️ Measures a packed Remodel shell with an explicit core and locale. */
import { createHash } from "node:crypto";
import { aggregateCoreResponses, aggregateShellScripts, settleResponseSamples } from "./🧪️startup-aggregate.mjs";
import { createRequire } from "node:module";
import { Readable } from "node:stream";
import { createGunzip } from "node:zlib";
import { readFile, writeFile } from "node:fs/promises";
const [address, locale, expected, output] = process.argv.slice(2);
if (process.argv.length !== 6 || !["en-US","de-DE"].includes(locale) || !/^[a-f0-9]{64}$/.test(expected ?? "") || !output) throw Error("usage: probe <loopback URL> <en-US|de-DE> <expected SHA-256> <new report.json>");
const limitMbit = process.env.SEMIO_REMODEL_STARTUP_LIMIT_MBIT;
if (limitMbit !== undefined && !/^[1-9][0-9]{0,2}$/u.test(limitMbit)) throw Error("startup limit must be a whole number from 1 to 999 Mbit/s");
const network = limitMbit === undefined ? null : { downloadMbit: Number(limitMbit), latencyMs: 30 };
const examples = JSON.parse(await readFile(new URL("./🧪️canonical-examples.json", import.meta.url), "utf8"));
const language = locale === "de-DE" ? "de" : "en";
const base = new URL(address);
if (base.protocol !== "http:" || !["127.0.0.1","localhost","[::1]"].includes(base.hostname) || base.pathname !== "/" || base.search || base.hash) throw Error("loopback site root required");
const manifestUrl = new URL(encodeURIComponent("🧾️packed.json"),base);
const readManifest = async () => { const r = await fetch(manifestUrl,{cache:"no-store"}); if (!r.ok) throw Error("manifest unavailable"); return r.text(); };
const manifestText = await readManifest();
const digest = text => createHash("sha256").update(text).digest("hex");
const manifestHash = digest(manifestText);
const files = JSON.parse(manifestText).files.filter(row => row.path === "🔌️plugin-modules/📸️remodel/semio_hub_remodel_component.core.wasm.gz.bin");
if (files.length !== 1 || files[0].sha256 !== expected || files[0].encoding !== "gzip" || !files[0].parts?.length) throw Error("manifest core does not match expected digest");
const core = files[0];
const copy = process.env.SEMIO_PLAYGROUND_COPY ?? process.env.HOME + "/.rb/pg";
const { chromium } = createRequire(copy + "/package.json")("@playwright/test");
const browser = await chromium.launch({headless:true});
const runs = [];
try {
  const context = await browser.newContext({locale,viewport:{width:1440,height:900},serviceWorkers:"block"});
  const page = await context.newPage();
  if (network) {
    const protocol = await context.newCDPSession(page);
    await protocol.send("Network.emulateNetworkConditions", {
      offline: false,
      latency: network.latencyMs,
      downloadThroughput: network.downloadMbit * 125_000,
      uploadThroughput: network.downloadMbit * 125_000,
    });
  }
  const rows = [], pending = [];
  context.on("response", response => {
    const request = response.request(), row = {url:response.url(),status:response.status(),type:request.resourceType(),...request.timing(),responseBodySize:null};
    rows.push(row);
    pending.push(request.sizes().then(sizes => { Object.assign(row, request.timing()); row.responseBodySize = sizes.responseBodySize; }).catch(() => undefined));
  });
  for (const phase of ["cold-context","warm-reload"]) {
    const start = rows.length;
    await page.goto(base.href,{waitUntil:"domcontentloaded",timeout:120000});
    const stamp = () => page.evaluate(() => performance.now());
    await page.locator("[data-semio-os-ready]").first().waitFor({state:"visible",timeout:180000});
    await page.locator('[data-slot="mode-dock-tab"]').first().waitFor({state:"visible",timeout:120000});
    const dockReadyMs = await stamp();
    const dismiss = page.locator('[data-semio-sample-offer] button').filter({hasText: locale === "de-DE" ? "Schließen" : "Close"}).first();
    if (await dismiss.isVisible()) await dismiss.click();
    const picker = page.locator(`[id="${examples.controlId}"]`);
    await picker.waitFor({state:"visible",timeout:120000});
    const examplesReadyMs = await stamp();
    const prior = Number(await picker.getAttribute("data-commit-sequence"));
    const current = (await picker.innerText()).trim();
    const chosen = examples.examples[current === examples.examples[0][language] ? 1 : 0][language];
    await picker.click();
    await page.getByRole("option",{name:chosen,exact:true}).click();
    await page.waitForFunction(({id,chosen,prior}) => {
      const element = document.getElementById(id);
      return element?.textContent?.trim() === chosen && Number(element.dataset.commitSequence) > prior;
    },{id:examples.controlId,chosen,prior},{timeout:180000});
    const firstCommitMs = await stamp();
    const timing = await page.evaluate(() => ({
      timeOrigin: performance.timeOrigin,
      navigation: performance.getEntriesByType("navigation").map(entry => entry.toJSON()),
      shellResources: performance.getEntriesByType("resource").filter(entry => {
        const url = new URL(entry.name);
        return url.origin === location.origin && /^\/assets\/[^/]+\.m?js$/u.test(url.pathname);
      }).map(entry => entry.toJSON()),
    }));
    const end = rows.length;
    const responseSamplesSettled = await settleResponseSamples(pending.slice(start, end), 1500);
    const observed = rows.slice(start, end).map(row => ({ ...row }));
    runs.push({
      phase, dockReadyMs, examplesReadyMs, firstCommitMs, exampleSelection: { control: examples.controlId, before: current, committed: chosen }, navigation: timing.navigation, responseSamplesSettled,
      coreFetch: aggregateCoreResponses(observed, core.parts, timing.timeOrigin),
      shellFetch: aggregateShellScripts(observed, base.origin, timing.timeOrigin),
      shellResources: timing.shellResources,
    });
  }
  await context.close();
} finally { await browser.close(); }
const packed = Readable.from((async function* () {
  for (const part of core.parts) {
    if (typeof part.path !== "string" || part.path.split("/").some(p => !p || p === "." || p === "..")) throw Error("invalid part path");
    const url = new URL(part.path.split("/").map(encodeURIComponent).join("/"),base);
    if (url.origin !== base.origin) throw Error("invalid part origin");
    const response = await fetch(url,{cache:"no-store"});
    if (!response.ok || !response.body) throw Error("part unavailable");
    const hash=createHash("sha256"); let bytes=0;
    for await (const chunk of response.body) { bytes+=chunk.length; hash.update(chunk); yield chunk; }
    if (bytes !== part.bytes || hash.digest("hex") !== part.sha256) throw Error("part identity mismatch");
  }
})()).pipe(createGunzip());
const hash=createHash("sha256"); let bytes=0;
for await (const chunk of packed) { bytes+=chunk.length; hash.update(chunk); }
if (bytes !== core.bytes || hash.digest("hex") !== expected || digest(await readManifest()) !== manifestHash) throw Error("core or manifest identity mismatch");
await writeFile(output,JSON.stringify({origin:base.origin,locale,expectedCoreSha256:expected,manifestSha256:manifestHash,coreBytes:bytes,network,runs,limitations:["Cold means fresh browser context only; OS and server caches may be warm", "Warm is a same-context reload after the first example commit", "Observed response body bytes are not guaranteed wire-transfer bytes; requests served from Cache Storage or worker requests may be absent","Page resources and context responses may omit worker requests","Ready marker is a shell milestone, not proof all controls are interactive","Core verified after timing; a transient replacement cannot be excluded"]},null,2)+"\n",{flag:"wx"});
