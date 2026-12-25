/** 🔬️ Timed trace of a first visit and a reload of a Forms site: `load-race-probe.mjs <origin or site folder> [seconds] [served|ordered]`.
 * `ordered` rewrites the served renderer bundle in flight to the boot order of the sources, so it is checked without a build. */
import { createRequire } from "node:module";
import { join } from "node:path";

const repository = join(import.meta.dirname, "../../../../../../..");
const fromSuite = createRequire(join(repository, "🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🟦️.ts"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(repository, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = createRequire(fromSuite.resolve("@playwright/test"))("playwright");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(repository, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const [target, seconds = "60", mode = "served"] = process.argv.slice(2);
const served = target.startsWith("http") ? null : Bun.serve({ port: 0, hostname: "127.0.0.1", fetch: async (request) => { const path = decodeURIComponent(new URL(request.url).pathname); const file = Bun.file(join(target, path.endsWith("/") ? path + "index.html" : path)); return (await file.exists()) ? new Response(file) : new Response("not found", { status: 404 }); } });
const origin = served ? `http://127.0.0.1:${served.port}/` : target;
const emulated = [
  ["const ct=IV(Y,Ge,a.exampleId);return Ve(ct)", "if((localStorage.getItem('semio.os.config')??'').includes('os.config.local-folders'))return Promise.resolve();const ct=IV(Y,Ge,a.exampleId);return globalThis.__boot=Ve(ct)"],
  ["return $e(0),()=>{Fe=!1,", "return setTimeout(async()=>{await globalThis.__boot?.catch?.(()=>{});Fe&&$e(0)},50),()=>{Fe=!1,"],
];
const browser = await chromium.launch();
const page = await (await browser.newContext()).newPage();
if (mode === "ordered") await page.route(/renderer-I[^/]*\.js$/, async (route) => {
  const response = await route.fetch();
  let body = await response.text();
  for (const [served, ordered] of emulated) {
    if (body.split(served).length !== 2) throw new Error(`not exactly once in the bundle: ${served}`);
    body = body.replace(served, () => ordered);
  }
  console.log("bundle ordered");
  await route.fulfill({ response, body });
});
let start = Date.now();
page.on("console", (message) => console.log(`${((Date.now() - start) / 1000).toFixed(2)} ${message.type()} ${message.text().slice(0, 1200)}`));
page.on("pageerror", (error) => console.log(`pageerror ${error.message}`));
await page.addInitScript(() => {
  const decoder = new TextDecoder();
  const printable = (bytes) => (decoder.decode(bytes.subarray(0, 6000)).match(/[A-Za-z][A-Za-z0-9 _.:\/#*@-]{5,}/g) ?? []).slice(0, 14).join(" ; ");
  const describe = (value, key = "", depth = 0) => {
    if (value instanceof ArrayBuffer) value = new Uint8Array(value);
    if (ArrayBuffer.isView(value)) return `b${value.byteLength}<${printable(new Uint8Array(value.buffer, value.byteOffset, value.byteLength))}>`;
    if (Array.isArray(value) && value.length > 16 && value.every((item) => typeof item === "number")) return describe(new Uint8Array(value), key, depth);
    if (typeof value === "string") return value.length > 90 ? value.slice(0, 90) + "…" : value;
    if (value === null || typeof value !== "object") return String(value);
    if (depth > 6) return "…";
    if (Array.isArray(value)) return `[${value.slice(0, 8).map((item) => describe(item, key, depth + 1)).join(",")}${value.length > 8 ? `,+${value.length - 8}` : ""}]`;
    return `{${Object.entries(value).filter(([name, item]) => item !== undefined && !/budget|retainedProgress|originalAdmission|activationGeneration|actorId|postedAtEpochMs|beat|grant|spent|assets|capabilities|quotas|module|receipt/.test(name)).map(([name, item]) => `${name}:${describe(item, name, depth + 1)}`).join(" ")}}`;
  };
  const Native = window.Worker;
  let next = 0;
  window.Worker = class extends Native {
    constructor(url, options) {
      super(url, options);
      const id = next++;
      const log = (direction, data) => {
        const text = describe(data);
        if (!/heartbeat|core-module|original-turn-receipt|^\{\}$/.test(text)) console.debug(`[w${id}${direction}] ${text.slice(0, 700)}`);
      };
      console.debug(`[w${id} new] ${String(url).slice(-60)}`);
      this.addEventListener("message", (event) => log("<", event.data));
      const post = this.postMessage.bind(this);
      this.postMessage = (data, transfer) => { log(">", data); post(data, transfer); };
    }
  };
});
for (const visit of ["first", "reload"]) {
  start = Date.now();
  console.log(`=== ${visit}`);
  await (visit === "first" ? page.goto(origin) : page.reload());
  await page.waitForTimeout(Number(seconds) * 1000);
  const shown = async () => (await page.locator("body").innerText()).replace(/\n+/g, " | ");
  console.log((await shown()).slice(0, 700));
  if (visit === "first") {
    await page.getByRole("button", { name: "Add Step" }).first().click();
    await page.waitForTimeout(10_000);
  }
  console.log(`${visit} body: ${await shown()}`);
}
await browser.close();
served?.stop(true);
