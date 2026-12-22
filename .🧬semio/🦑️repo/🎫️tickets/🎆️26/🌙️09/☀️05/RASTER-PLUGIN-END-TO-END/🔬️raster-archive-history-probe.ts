import assert from "node:assert/strict";
import { chromium } from "playwright";

const address = process.argv[2];
assert(address, "Pass the managed Raster browser address.");
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", ...(process.platform === "darwin" ? ["--use-angle=metal"] : [])] });
try {
  const page = await browser.newPage();
  const taps = [
    {
      suffix: "/📥️document-load-effects/🟦️.ts",
      pattern: /const sprBytes = coerceWireBytes\(payload\.spr\);/,
      diagnostic: 'console.warn("[archive effect]", packBytes?.byteLength, sprBytes?.byteLength);',
    },
    {
      suffix: "/🧳️archive-transfer/🟦️.ts",
      pattern: /const root = \{ pack: Uint8Array\.from\(archive\.parent_pack\), spr: Uint8Array\.from\(archive\.parent_spr\) \};/,
      diagnostic: 'console.warn("[archive transfer]", root.pack.byteLength, root.spr.byteLength);',
    },
    {
      suffix: "/🧳️archive-transfer/🟦️.ts",
      pattern: /const replyFrames = await this\.ledger\.send\(step\.command\);/,
      diagnostic: 'if (step.command.LoadDocumentArchive) { const a=step.command.LoadDocumentArchive.archive; console.warn("[archive command]", a.parent_pack.length, a.parent_spr.length); }',
      before: true,
    },
  ];
  await page.route(url => taps.some(tap => decodeURIComponent(url.pathname).endsWith(tap.suffix)), async route => {
    const path = decodeURIComponent(new URL(route.request().url()).pathname);
    const response = await route.fetch();
    let body = await response.text();
    for (const tap of taps.filter(row => path.endsWith(row.suffix))) {
      assert(tap.pattern.test(body), "Missing live diagnostic location: " + path);
      body = body.replace(tap.pattern, anchor => tap.before ? tap.diagnostic + anchor : anchor + tap.diagnostic);
    }
    await route.fulfill({ response, body });
  });
  page.on("console", event => {
    const line = event.text();
    if (/archive effect|archive transfer|archive command|load\.incomplete|documentTransfer\.load-failed/.test(line)) console.log(line.slice(0, 1000));
  });
  page.on("pageerror", error => console.error("page", error.message));
  const result = await page.goto(address, { waitUntil: "commit", timeout: 15_000 });
  assert(result?.ok());
  await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), null, { timeout: 80_000 });
  console.log("ready", await page.locator("[data-semio-os-ready]").count(), "error", await page.locator("[data-semio-os-error]").count());
} finally {
  await browser.close();
}
