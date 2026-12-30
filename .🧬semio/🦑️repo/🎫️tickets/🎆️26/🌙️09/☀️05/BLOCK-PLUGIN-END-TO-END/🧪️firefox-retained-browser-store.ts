import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import retained from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧪️tests/retained-browser-attachment.json" with { type: "json" };

const owner = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧪️tests/🌍️browser/🚪️page.ts");
const bundle = await Bun.build({ entrypoints: [owner], target: "browser" });
assert.ok(bundle.success, bundle.logs.map(String).join("\n"));
const pageScript = await bundle.outputs[0]!.text();
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  routes: {
    "/": new Response('<!doctype html><script type="module" src="/page.js"></script>', { headers: { "content-type": "text/html" } }),
    "/page.js": new Response(pageScript, { headers: { "content-type": "text/javascript" } }),
  },
});
const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "firefox-store-"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= resolve(".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { firefox } = await import("playwright");
let browser: import("playwright").Browser | undefined;
try {
  const env = { ...process.env };
  if (process.platform === "darwin") {
    env.MOZ_APP_DATA = join(folder, "data");
    env.MOZ_LOCAL_APP_DATA = join(folder, "cache");
    await Promise.all([mkdir(env.MOZ_APP_DATA), mkdir(env.MOZ_LOCAL_APP_DATA)]);
  }
  browser = await firefox.launch({ env });
  const context = await browser.newContext();
  const first = await context.newPage();
  const second = await context.newPage();
  for (const page of [first, second]) {
    await page.goto(server.url.href);
    await page.waitForFunction(() => "harness" in window);
  }
  const initial = await first.evaluate(async (input) => (window as any).harness.retainedAttachmentOpen("retained", input), retained);
  assert.equal(initial.reopened, retained.original);
  assert.equal(initial.file.byteSize, retained.byteSize);
  assert.equal(initial.referenceCount, retained.references);
  await first.reload();
  await first.waitForFunction(() => "harness" in window);
  const reopened = await first.evaluate(({ input, file }) => (window as any).harness.retainedAttachmentCopy("retained", input, file), { input: retained, file: initial.file });
  assert.deepEqual(reopened, { afterReload: true, checkpoint: retained.checkpoint, exactAfterPurge: true, copy: retained.copy, holderCount: 1, remaining: [retained.copy], retainedRoot: true, finalHolders: 0 });
  assert.deepEqual(await first.evaluate(() => (window as any).harness.write("versions", "one", null)), { ok: true, revision: 1 });
  await second.evaluate(() => (window as any).harness.newer("versions"));
  assert.equal(await first.evaluate(() => (window as any).harness.retired()), 1);
  assert.deepEqual(await first.evaluate(() => (window as any).harness.write("versions", "two", 1)), { ok: false, reason: "outdated" });
  console.log("Firefox exact retained bytes, duplicate and purge, and IndexedDB upgrade retirement");
} finally {
  try { await browser?.close(); }
  finally { server.stop(true); await rm(folder, { recursive: true, force: true }); }
}
