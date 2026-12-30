/** ⌨️ Checks keyboard history on the exact R12 bundle, with an optional scoped barrier correction. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { plugin } from "bun";
import type { BrowserContext } from "playwright";

const [folder, correction] = process.argv.slice(2);
assert.ok(folder, "Pass the exact R12 Pages directory");
assert.ok(correction === undefined || correction === "--scoped-barrier");
const hash = "f197a85e76ebb79131f80aacc85241c0beab8036d8725bcec5c9902fb5df2a72";

declare global {
  var __rasterScopedHistoryProbe: (context: BrowserContext) => Promise<void>;
}
globalThis.__rasterScopedHistoryProbe = async context => {
  await context.route("**/assets/chunk-CRGEaRyu.js", async route => {
    const response = await route.fetch();
    const bytes = await response.body();
    assert.equal(createHash("sha256").update(bytes).digest("hex"), hash);
    if (!correction) return route.fulfill({ response });
    const code = bytes.toString("utf8");
    const start = code.indexOf("ke=x.useCallback(Te=>f.inputBarrier");
    const end = code.indexOf("kI($.rootRef,Pe)", start);
    assert.ok(start >= 0 && end > start);
    const keyboard = code.slice(start, end);
    assert.equal(keyboard.split("Mp(").length - 1, 9);
    const body = code.slice(0, start) + keyboard.replaceAll("Mp(", "Mp($.rootRef,") + code.slice(end);
    const headers = { ...response.headers() };
    delete headers["content-length"];
    delete headers.etag;
    await route.fulfill({ response, headers, body });
  }, { times: 1 });
};

const target = join(import.meta.dir, "raster-release-browser.ts");
let source = await readFile(target, "utf8");
const replace = (anchor: string, value: string) => {
  assert.equal(source.split(anchor).length, 2, `Packed gate anchor changed: ${anchor}`);
  source = source.replace(anchor, value);
};
const context = '  const context = await browser.newContext({ locale, viewport: { width: 1600, height: 1050 }, acceptDownloads: true });';
replace(context, context + "\n  await globalThis.__rasterScopedHistoryProbe(context);");
const waitForPixels = '}, { selector, prior: existing }, { polling: 250, timeout: bootLimit })';
replace(waitForPixels, waitForPixels.replace("bootLimit", "8000"));
await plugin({ name: "packed-scoped-history", setup(build) {
  build.onLoad({ filter: /raster-release-browser[.]ts$/u }, () => ({ contents: source, loader: "ts", resolveDir: dirname(target) }));
} });
const { verifyRasterScenarios } = await import(target);
await verifyRasterScenarios(resolve(folder), /^Rectangle selection and history$/u, 1);
