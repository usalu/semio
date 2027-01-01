/** 🧪 Runs the Draw writer-fence regression against two pages in a browser. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { captureDrawRecoveryFileV1, observeUnavailableDrawCustodyV1 } from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🤝️forced-copy.mjs";

const bundle = await Bun.build({
  entrypoints: [fileURLToPath(new URL("./draw-force-handover-fixture-dec30.mjs", import.meta.url))],
  target: "browser",
  write: false,
});
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    return new URL(request.url).pathname === "/fixture.js"
      ? new Response(bundle.outputs[0], { headers: { "content-type": "text/javascript" } })
      : new Response('<!doctype html><meta charset="utf-8"><button>Save recovery</button><script type="module" src="/fixture.js"></script>', { headers: { "content-type": "text/html" } });
  },
});
process.env.PLAYWRIGHT_BROWSERS_PATH = join(process.cwd(), ".🧬semio", "🦑️repo", "⚡️cache", "tools", "ms-playwright");
const { chromium, firefox, webkit } = await import("playwright");
const engines = { chromium, firefox, webkit };
const name = process.argv[2] ?? "chromium";
if (!engines[name]) throw new Error(`Unknown browser: ${name}`);
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
await mkdir(generated, { recursive: true });
const scratch = await mkdtemp(join(generated, "writer-fence-"));
let browser;
try {
  browser = await engines[name].launch({
    headless: true,
    downloadsPath: scratch,
    ...(name === "chromium" ? { args: ["--disable-gpu"] } : {}),
  });
  const context = await browser.newContext();
  const custodyPrefix = "semio-local-documents-custody:";
  const open = async path => {
    const page = await context.newPage();
    if (path === "/original") {
      await page.addInitScript(observeUnavailableDrawCustodyV1, custodyPrefix);
      await page.addInitScript(captureDrawRecoveryFileV1);
    }
    page.on("pageerror", error => console.error(error));
    await page.goto(new URL(path, server.url).href);
    await page.waitForFunction(() => window.fixture, undefined, { timeout: 8000 });
    return page;
  };
  const original = await open("/original");
  const owner = await original.evaluate(() => window.fixture.claim());
  assert.equal(owner.role, "editor");
  assert.deepEqual(await original.evaluate(epoch => window.fixture.write(epoch, "original revision", null), owner.epoch), { ok: true, revision: 1 });
  const replacement = await open("/replacement");
  assert.deepEqual(await replacement.evaluate(() => window.fixture.claim()), { role: "viewer" });
  const custody = custodyPrefix + "forced-handover";
  await replacement.evaluate(name => new Promise((resolve, reject) => {
    navigator.locks.request(name, () => {
      resolve();
      return new Promise(release => { window.releaseFixtureCustody = release; });
    }).catch(reject);
  }), custody);
  await assert.rejects(original.evaluate(epoch => window.fixture.write(epoch, "blocked write", 1), owner.epoch), /browser-custody.busy/u);
  assert.deepEqual(await original.evaluate(async name => ({
    refusals: window.__drawCustodyRefusals.get(name),
    queued: (await navigator.locks.query()).pending.some(lock => lock.name === name),
  }), custody), { refusals: 1, queued: false });
  await replacement.evaluate(() => window.releaseFixtureCustody());
  const takeover = await replacement.evaluate(() => window.fixture.takeOver());
  assert.equal(takeover.role, "editor");
  assert.equal(takeover.epoch, owner.epoch + 1);
  await original.waitForFunction(() => window.fixture.events().losses.length === 1, undefined, { timeout: 8000 });
  assert.deepEqual(await original.evaluate(() => window.fixture.events()), {
    receivedAsks: ["forced-handover"], losses: [{ key: "forced-handover", epochCleared: true }], graceful: [], hasEpoch: false,
  });
  assert.equal(await replacement.evaluate(() => window.fixture.writerCount()), 1);
  assert.deepEqual(await replacement.evaluate(epoch => window.fixture.write(epoch, "replacement revision", 1), takeover.epoch), { ok: true, revision: 2 });
  assert.deepEqual(await original.evaluate(epoch => window.fixture.write(epoch, "stale overwrite", 2), owner.epoch), { ok: false, reason: "follower" });
  assert.deepEqual(await original.evaluate(() => window.fixture.read()), { revision: 2, value: "replacement revision" });
  await original.getByRole("button", { name: "Save recovery" }).click();
  await original.waitForFunction(() => window.recoveryResult, undefined, { timeout: 8000 });
  assert.deepEqual(await original.evaluate(() => window.recoveryResult), {
    name: "recovery.semio-document", mime: "application/vnd.semio.document", value: "displaced unsaved revision",
  });
  assert.deepEqual(await replacement.evaluate(() => window.fixture.read()), { revision: 2, value: "replacement revision" });
  console.log(`${name} ${browser.version()} passed forced takeover, stale-write fencing and the portable recovery round trip.`);
} finally {
  await browser?.close();
  server.stop(true);
  await rm(scratch, { recursive: true, force: true });
}
