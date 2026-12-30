/** 🛡️ Checks activation and hold behavior with the real packed site and Chromium service-worker lifecycle. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium } from "playwright";
import { packStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts";

const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "hu-"));
let server: ReturnType<typeof Bun.serve> | undefined;
let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
try {
  const sources = join(folder, "s");
  await mkdir(sources);
  await writeFile(join(sources, "index.html"), '<!doctype html><html><body><main></main><script type="module" src="/fixture.js"></script></body></html>');
  const pack = async (version: string) => {
    await writeFile(join(sources, "fixture.js"), `document.documentElement.dataset.fixture = "${version}";`);
    const out = join(folder, version);
    await packStaticSite({ source: sources, out });
    return out;
  };
  let serving = await pack("v1");
  const next = await pack("v2");
  const oldWorker = await Bun.file(join(serving, "semio-update-worker.js")).text();
  const nextWorker = await Bun.file(join(next, "semio-update-worker.js")).text();
  assert.notEqual(oldWorker, nextWorker);
  server = Bun.serve({
    hostname: "127.0.0.1",
    port: 0,
    async fetch(request) {
      const path = new URL(request.url).pathname;
      const name = new Map([
        ["/", "index.html"], ["/fixture.js", "fixture.js"], ["/semio-boot.js", "semio-boot.js"],
        ["/semio-update-worker.js", "semio-update-worker.js"], ["/semio-site.json", "semio-site.json"],
      ]).get(path);
      if (!name) return new Response(null, { status: 404 });
      const file = Bun.file(join(serving, name));
      return new Response(file, { headers: { "content-type": file.type, "cache-control": "no-store" } });
    },
  });
  const url = server.url.href;
  browser = await chromium.launch();
  const context = await browser.newContext({ locale: "de-AT" });
  const page = await context.newPage();
  const notice = page.locator("#semio-held-update");
  await page.goto(url);
  await page.waitForFunction(() => navigator.serviceWorker.controller?.state === "activated");
  assert.equal(await notice.count(), 0, "First install has a controlling worker and no notice.");
  serving = next;
  await page.evaluate(async () => {
    const registration = await navigator.serviceWorker.getRegistration();
    if (!registration) throw new Error("Missing registered worker");
    await registration.update();
  });
  await notice.waitFor({ state: "visible" });
  assert.match(await notice.getByRole("status").innerText(), /Ein Update ist bereit/u);
  assert.equal(await page.evaluate(async () => (await navigator.serviceWorker.getRegistration())?.waiting?.state), "installed");
  await notice.getByRole("button", { name: "Ausblenden" }).click();
  await notice.waitFor({ state: "detached" });
  assert.equal(await page.evaluate(async () => (await navigator.serviceWorker.getRegistration())?.waiting?.state), "installed");
  await page.close();
  const returned = await context.newPage();
  await returned.goto(url);
  await returned.waitForFunction(async () => {
    const registration = await navigator.serviceWorker.getRegistration();
    return registration?.active?.state === "activated" && registration.waiting === null && registration.installing === null && navigator.serviceWorker.controller !== null;
  });
  assert.equal(await returned.locator("#semio-held-update").count(), 0);
  console.log("The real packed worker waits while its client is open and activates after the last client closes.");
} finally {
  await browser?.close();
  await server?.stop(true);
  await rm(folder, { recursive: true, force: true });
}
