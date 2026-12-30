import { strict as assert } from "node:assert";
import { join } from "node:path";
process.env.PLAYWRIGHT_BROWSERS_PATH = join(process.cwd(), ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, webkit } = await import("playwright");
const engine = process.argv[2] === "webkit" ? "webkit" : "chromium";
const built = await Bun.build({ entrypoints: [join(import.meta.dir, "browser-writer-probe-entry.ts")], target: "browser", format: "esm" });
if (!built.success) throw new Error(JSON.stringify(built.logs));
const js = await built.outputs[0]!.text();
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
  return new URL(request.url).pathname === "/entry.js" ? new Response(js, { headers: { "content-type": "application/javascript" } }) : new Response('<!doctype html><script type="module" src="/entry.js"></script>', { headers: { "content-type": "text/html" } });
} });
const browser = await (engine === "webkit" ? webkit : chromium).launch({ headless: true });
try {
  const context = await browser.newContext(), first = await context.newPage(), second = await context.newPage(), origin = `http://127.0.0.1:${server.port}`;
  await Promise.all([first.goto(origin), second.goto(origin)]);
  await Promise.all([first.waitForFunction(() => !!(globalThis as any).probe), second.waitForFunction(() => !!(globalThis as any).probe)]);
  const db = `writer-probe-${crypto.randomUUID()}`;
  await first.evaluate(db => (globalThis as any).probe.setup(db, "first"), db);
  await second.evaluate(db => (globalThis as any).probe.setup(db, "second"), db);
  await first.evaluate(() => (globalThis as any).probe.create());
  const firstBinding = await first.evaluate(() => (globalThis as any).probe.open());
  assert.equal(firstBinding.kind, "browser");
  assert.equal((await first.evaluate(e => (globalThis as any).probe.write(e, null, 11), firstBinding.epoch)).ok, true);
  assert.equal((await second.evaluate(() => (globalThis as any).probe.claim())).role, "viewer");
  await first.evaluate(() => (globalThis as any).probe.release());
  let secondClaim: any;
  for (let i = 0; i < 30; i++) { secondClaim = await second.evaluate(() => (globalThis as any).probe.claim()); if (secondClaim.role === "editor") break; await new Promise(resolve => setTimeout(resolve, 50)); }
  assert.equal(secondClaim.role, "editor");
  assert.ok(secondClaim.epoch > firstBinding.epoch);
  const stale = await first.evaluate(e => (globalThis as any).probe.write(e, 1, 22), firstBinding.epoch);
  assert.deepEqual(stale, { ok: false, reason: "follower" });
  assert.equal((await second.evaluate(e => (globalThis as any).probe.write(e, 1, 33), secondClaim.epoch)).ok, true);
  assert.deepEqual(await first.evaluate(() => (globalThis as any).probe.read()), { revision: 2, bytes: [33] });
  const kept = await first.evaluate(() => (globalThis as any).probe.keep());
  assert.deepEqual(kept, { name: "Named document", schema: "fixture", bytes: [44] });
  const retired = await first.evaluate(() => (globalThis as any).probe.refuseRetiredKeep());
  assert.deepEqual(retired, { fault: "browser-document.program-retired", closed: true, checkpoint: false, visible: false, writer: false });
  const startupKey = "fixture-startup";
  const boot = await first.evaluate(key => (globalThis as any).probe.claim(key), startupKey);
  assert.equal(boot.role, "editor");
  assert.equal((await second.evaluate(key => (globalThis as any).probe.claim(key), startupKey)).role, "viewer");
  const refused = await first.evaluate(([key, epoch]) => (globalThis as any).probe.refuseStartup(key, epoch), [startupKey, boot.epoch]);
  assert.deepEqual(refused, { initial: { ok: true, revision: 1 }, receipt: null, epoch: null });
  await second.waitForFunction(async key => (await (globalThis as any).probe.claim(key)).role === "editor", startupKey);
  const reopened = await second.evaluate(key => (globalThis as any).probe.claim(key), startupKey);
  assert.ok(reopened.epoch > boot.epoch);
  console.log(JSON.stringify({ result: "passed", engine, initialEpoch: firstBinding.epoch, laterEpoch: secondClaim.epoch, stale, finalRevision: 2, kept, retired, startup: { refused, reopened } }));
  await context.close();
} finally { await browser.close(); server.stop(true); }
