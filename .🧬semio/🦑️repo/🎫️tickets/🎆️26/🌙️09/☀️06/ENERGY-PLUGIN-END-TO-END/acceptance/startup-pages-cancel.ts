/** 🛑️ Cancels and resumes an actual Pages engine download through its installed service worker. */
import {strict as assert} from "node:assert";
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {ready, until} from "./lib.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [folder, output] = process.argv.slice(2).map(path => resolve(path));
assert.ok(folder && output);
const release = await Bun.file(`${folder}/release.json`).json() as {large: Record<string, string>};
const engine = Object.keys(release.large).find(path => path.includes("/🔋️energy/") && path.endsWith(".core.wasm.gz.bin"));
assert.ok(engine);
const {server: origin, url} = await serveStaticSite(folder);
const browser = await chromium.launch({headless: true, args});
const engineBody = Bun.file(folder + engine);
const firstChunk = Math.min(2 ** 22, Math.floor(engineBody.size / 2));
assert.ok(firstChunk, "The exported engine must have a partial response to cancel");
let requests = 0;
const proxy = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  idleTimeout: 45,
  async fetch(request) {
    const incoming = new URL(request.url);
    if (decodeURIComponent(incoming.pathname) === engine && ++requests === 1) {
      return new Response(new ReadableStream({
        async start(stream) {stream.enqueue(new Uint8Array(await engineBody.slice(0, firstChunk).arrayBuffer()));},
      }), {headers: {"content-type": "application/octet-stream", "content-length": String(engineBody.size)}});
    }
    return fetch(new URL(incoming.pathname + incoming.search, url), {method: request.method, redirect: "manual", signal: request.signal});
  },
});
try {
  const unsupported = await browser.newContext({locale: "en-GB", serviceWorkers: "block"});
  try {
    const page = await unsupported.newPage();
    const engineRequests: string[] = [];
    page.on("request", request => {if (decodeURIComponent(new URL(request.url()).pathname) === engine) engineRequests.push(request.url());});
    await page.addInitScript(() => Object.defineProperty(WebAssembly, "Suspending", {value: undefined}));
    await page.goto(`${url}?plugin=energy`);
    await page.getByRole("alert").filter({hasText: /Browser/u}).waitFor({timeout: 10_000});
    assert.deepEqual(engineRequests, []);
    assert.equal(await page.locator("[data-semio-os-ready]").count(), 0);
    console.log("PASS the staged site explains an unsupported browser before requesting the engine");
  } finally {await unsupported.close();}
  const session = await browser.newContext({locale: "en-GB", viewport: {width: 1600, height: 1000}});
  const page = await session.newPage();
  const context = siteContext(page, `${proxy.url.href}?plugin=energy`, output, "startup-pages-cancel", {count: 0});
  await page.goto(context.url);
  await page.waitForFunction(() => Number(document.querySelector('[role="progressbar"]')?.getAttribute("aria-valuenow")) > 0);
  assert.equal(requests, 1);
  await page.getByRole("button", {name: "Cancel download"}).click({timeout: 7000});
  assert.equal(await page.locator("[data-semio-os-ready]").count(), 0);
  await page.getByRole("status").getByRole("button", {name: "Resume download"}).click({timeout: 7000});
  assert.ok(await until(() => Promise.resolve(requests === 2), 7000, 100), `the resumed download starts a second request, saw ${requests}`);
  assert.ok(await ready(context), "the actual site starts after retrying the cancelled engine");
  assert.equal(requests, 2);
  assert.deepEqual(context.errors, []);
  console.log("PASS the staged service worker allows a cancelled engine download to resume and mount the model");
} finally {
  await browser.close();
  await proxy.stop(true);
  await new Promise<void>(done => origin.close(() => done()));
}
