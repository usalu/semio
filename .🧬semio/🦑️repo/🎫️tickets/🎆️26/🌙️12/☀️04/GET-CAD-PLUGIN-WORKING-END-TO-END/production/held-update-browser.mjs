/** 🛡️ Keeps an active browser tab intact while a new packed worker waits at the same origin. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { close, session } from "./checks-lib.mjs";

const [candidate, before, release, mode] = process.argv.slice(2);
assert.ok(mode === undefined || mode === "--simulate-earlier-worker");
assert.match(release ?? "", /^[0-9a-f]{12}$/u);
const manifest = JSON.parse(await readFile(join(candidate, "semio-site.json"), "utf8"));
assert.equal(manifest.release, release);
const worker = "semio-update-worker.js";
const [storedPrior, next] = await Promise.all([before, candidate].map(path => readFile(join(path, worker))));
const prior = mode === undefined ? storedPrior : Buffer.concat([storedPrior, Buffer.from("\n/* earlier diagnostic worker */\n")]);
assert.notDeepEqual(prior, next, "Use two different exact worker artifacts");

const { server, origin } = await serveStaticSite(candidate);
const dispatch = server.listeners("request");
server.removeAllListeners("request");
let served = prior;
server.on("request", (request, response) => {
  if (new URL(request.url, origin).pathname === "/" + worker) {
    response.writeHead(200, { "content-type": "text/javascript", "cache-control": "no-store" });
    response.end(served);
    return;
  }
  for (const listener of dispatch) listener.call(server, request, response);
});

let browser;
try {
  browser = await session(new URL("/", origin).href);
  const { context, page, url } = browser;
  await context.addInitScript(() => Object.defineProperty(navigator, "languages", { value: ["en-US"] }));
  const withoutJspi = () => {
    for (const method of ["Suspending", "promising"]) Object.defineProperty(WebAssembly, method, { value: undefined });
  };
  if (mode !== undefined) await page.addInitScript(withoutJspi);
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  await page.goto(url);
  if (mode === undefined) await browser.load();
  const active = tab => tab.waitForFunction(() => navigator.serviceWorker.controller?.state === "activated", null, { timeout: 15000 });
  await active(page);
  const opened = await page.evaluate(() => performance.timeOrigin);
  assert.equal(await page.locator("#semio-held-update").count(), 0, "First installation showed an update notice");

  const other = await context.newPage();
  other.on("pageerror", error => errors.push(error.message));
  await other.addInitScript(withoutJspi);
  await other.goto(url);
  await active(other);
  const otherOpened = await other.evaluate(() => performance.timeOrigin);
  served = next;
  await page.evaluate(async () => { await (await navigator.serviceWorker.getRegistration()).update(); });
  const notice = page.locator("#semio-held-update");
  await notice.getByRole("status").filter({ hasText: "An update is ready" }).waitFor({ timeout: 15000 });
  const waiting = () => page.evaluate(async () => {
    const registration = await navigator.serviceWorker.getRegistration();
    return { active: registration?.active?.state, waiting: registration?.waiting?.state, opened: performance.timeOrigin };
  });
  const beforeDismiss = await waiting();
  let dismissed = false;
  if (beforeDismiss.waiting === "installed") {
    await notice.getByRole("button", { name: "Dismiss" }).click({ timeout: 5000 });
    assert.equal(await notice.count(), 0);
    dismissed = true;
  }
  const after = await waiting();
  assert.equal(after.opened, opened, "The original tab reloaded during the worker update");
  assert.equal(await other.evaluate(() => performance.timeOrigin), otherOpened, "The second tab reloaded during the worker update");
  if (mode === undefined) assert.ok(await page.locator("#cad-play-shape .semio-world-3d-host[data-instances-json]").isVisible(), "The original CAD drawing disappeared");
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ release, noticeShown: true, beforeDismiss, after, retainedTabs: 2, dismissed, simulatedPredecessor: mode !== undefined }));
} finally {
  await browser?.close();
  await close();
  server.closeAllConnections();
  await new Promise(resolve => server.close(resolve));
}
