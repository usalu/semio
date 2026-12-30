import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { gzipSync } from "node:zlib";
import { chromium } from "playwright";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🧪️tests/🧫️fixtures/🔣️.json";

const bytes = gzipSync(Buffer.from(fixture.program, "hex"));
const digest = createHash("sha256").update(bytes).digest("hex");
const part = { path: "/semio-parts/" + digest + ".gzpart", bytes: bytes.length };
const core = "/core.wasm";
const manifest = { version: 1, entries: [], files: [{ path: core, type: "application/octet-stream", encoding: "identity", bytes: bytes.length, sha256: digest, parts: [part] }] };
const build = await Bun.build({ entrypoints: ["🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🛰️routes/🟦️.ts"], target: "browser", format: "esm" });
assert.ok(build.success, String(build.logs));

let sent = 0, sawFirst!: () => void, release!: () => void;
const requested = new Promise<void>(resolve => { sawFirst = resolve; });
const gate = new Promise<void>(resolve => { release = resolve; });
const server = Bun.serve({
  hostname: "127.0.0.1", port: 0,
  async fetch(request) {
    const path = new URL(request.url).pathname;
    if (path === "/routes.js") return new Response(build.outputs[0], { headers: { "content-type": "text/javascript" } });
    if (path === part.path) {
      sent++;
      sawFirst();
      await gate;
      return new Response(bytes);
    }
    if (path === "/") {
      const script = `import { installStaticRoutesV1 } from "/routes.js";
        installStaticRoutesV1(${JSON.stringify(manifest)});
        window.run = () => {
          const controller = new AbortController();
          window.cancel = () => controller.abort();
          window.answer = fetch(${JSON.stringify(core)}, { signal: controller.signal }).then(async response => {
            const bytes = await response.arrayBuffer();
            return Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", bytes)), byte => byte.toString(16).padStart(2, "0")).join("");
          }).catch(error => ({ name: error.name, cancelled: controller.signal.aborted, reason: controller.signal.reason?.name }));
        };`;
      return new Response(`<!doctype html><script type="module">${script}</script>`, { headers: { "content-type": "text/html" } });
    }
    return new Response(null, { status: 404 });
  },
});

const browser = await chromium.launch({ channel: "chrome", headless: true });
try {
  const context = await browser.newContext();
  type View = { run(): void; cancel(): void; answer: Promise<string | { name: string; cancelled: boolean; reason?: string }> };
  const makePage = async () => {
    const page = await context.newPage();
    await page.goto(server.url.href);
    await page.waitForFunction(() => "run" in window);
    return page;
  };
  const first = await makePage();
  await first.evaluate(() => (window as unknown as View).run());
  await Promise.race([requested, new Promise<never>((_, reject) => {
    const signal = AbortSignal.timeout(10000);
    signal.addEventListener("abort", () => reject(signal.reason), { once: true });
  })]);
  const second = await makePage(), cancelled = await makePage();
  await second.evaluate(() => (window as unknown as View).run());
  await cancelled.evaluate(() => (window as unknown as View).run());
  await first.waitForFunction(async () => (await navigator.locks.query()).pending?.length === 2, null, { timeout: 10000 });
  await cancelled.evaluate(() => (window as unknown as View).cancel());
  const rejection = await cancelled.evaluate(() => (window as unknown as View).answer);
  assert.ok(typeof rejection !== "string" && rejection.cancelled && rejection.reason === "AbortError", JSON.stringify(rejection));
  release();
  const answers = await Promise.all([first, second].map(page => page.evaluate(() => (window as unknown as View).answer)));
  assert.deepEqual(answers, [digest, digest]);
  assert.equal(sent, 1);
  console.log(JSON.stringify({ received: answers.length, cancelled: true, requests: sent, bytes: bytes.length }));
} finally {
  release();
  await browser.close();
  await server.stop(true);
}
