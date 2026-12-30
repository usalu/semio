/** ⏱️ Measures a packed Remodel shell with an explicit core and locale. */
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { Readable } from "node:stream";
import { createGunzip } from "node:zlib";
import { writeFile } from "node:fs/promises";
const [address, locale, expected, output] = process.argv.slice(2);
if (process.argv.length !== 6 || !["en-US","de-DE"].includes(locale) || !/^[a-f0-9]{64}$/.test(expected ?? "") || !output) throw Error("usage: probe <loopback URL> <en-US|de-DE> <expected SHA-256> <new report.json>");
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
let result;
try {
  const context = await browser.newContext({locale,viewport:{width:1440,height:900},serviceWorkers:"block"});
  const responses = [];
  context.on("response", response => { const request=response.request(); responses.push({url:response.url(),status:response.status(),type:request.resourceType(),timing:request.timing()}); });
  const page = await context.newPage();
  await page.addInitScript(() => { const record = () => { if (window.__semioReadyMs === undefined && document.querySelector("[data-semio-os-ready]")) window.__semioReadyMs = performance.now(); }; new MutationObserver(record).observe(document,{childList:true,subtree:true,attributes:true,attributeFilter:["data-semio-os-ready"]}); record(); });
  await page.goto(base.href,{waitUntil:"domcontentloaded",timeout:120000});
  await page.locator("[data-semio-os-ready]").first().waitFor({state:"visible",timeout:180000});
  await page.locator('[data-slot="mode-dock-tab"]').first().waitFor({state:"visible",timeout:120000});
  await page.locator('[id="remodeling.media"]').first().waitFor({state:"attached",timeout:120000});
  result = await page.evaluate(() => ({readyMarkerMs:window.__semioReadyMs ?? null,checkedMs:performance.now(),navigation:performance.getEntriesByType("navigation").map(x=>x.toJSON()),pageResources:performance.getEntriesByType("resource").map(x=>x.toJSON())}));
  if (result.readyMarkerMs === null) throw Error("ready marker was not timed");
  result.responses = responses;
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
await writeFile(output,JSON.stringify({origin:base.origin,locale,expectedCoreSha256:expected,manifestSha256:manifestHash,coreBytes:bytes,...result,limitations:["Fresh browser context; OS and server caches may be warm","Page resources and context responses may omit worker requests","Ready marker is a shell milestone, not proof all controls are interactive","Core verified after timing; a transient replacement cannot be excluded"]},null,2)+"\n",{flag:"wx"});
