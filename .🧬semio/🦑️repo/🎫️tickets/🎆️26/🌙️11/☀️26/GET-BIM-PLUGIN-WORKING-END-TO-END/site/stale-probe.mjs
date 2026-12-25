/** 🔎️ Which actions leave the page and which answer carries `interactive-job.stale` when a typed point completes a wall: every message to and from the workers is read as text. usage from the repository root:
 * bun stale-probe.mjs <url> <folder>. */
import { createRequire } from "node:module";
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { createDriver } from "../bim-editor-driver.ts";

const [url, out] = process.argv.slice(2), folder = resolve(out); mkdirSync(folder, { recursive: true });
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB" });
await context.addInitScript(() => {
  window.wire = [];
  const decoder = new TextDecoder();
  const read = (value, depth = 0, found = []) => {
    if (depth > 6 || value == null) return found;
    if (typeof value === "string") found.push(value);
    else if (ArrayBuffer.isView(value) || value instanceof ArrayBuffer) { const bytes = ArrayBuffer.isView(value) ? new Uint8Array(value.buffer, value.byteOffset, value.byteLength) : new Uint8Array(value); if (bytes.length < 200000) found.push(decoder.decode(bytes)); }
    else if (typeof value === "object") for (const [key, inner] of Object.entries(value)) { found.push(key); read(inner, depth + 1, found); }
    return found;
  };
  const note = (way, data) => { const text = read(data).join(" "); const hit = [...new Set(text.match(/interactive-job\.stale|engagement(Input|Submit|Abort|PossibleSelect)|canvas(Pointer\w+|Escape|Key\w*)|interactionHover|noteShellCommand|setActiveTool|startTool|previewResult|setCamera/gu) ?? [])]; if (hit.length) window.wire.push({ at: Math.round(performance.now()), way, hit, text: text.replace(/[^ -~]+/gu, " ").slice(0, 6000), kind: typeof data?.kind === "string" ? data.kind : data?.type }); };
  for (const proto of [Worker.prototype, MessagePort.prototype]) {
    const post = proto.postMessage;
    proto.postMessage = function (data, ...rest) { note("out", data); return post.call(this, data, ...rest); };
    const add = proto.addEventListener;
    proto.addEventListener = function (type, listener, ...rest) { if (type === "message" && typeof listener === "function") { const inner = listener; listener = function (event) { note("in", event.data); return inner.call(this, event); }; } return add.call(this, type, listener, ...rest); };
    const on = Object.getOwnPropertyDescriptor(proto, "onmessage");
    if (on?.set) Object.defineProperty(proto, "onmessage", { ...on, set(listener) { on.set.call(this, listener && function (event) { note("in", event.data); return listener.call(this, event); }); } });
  }
});
const page = await context.newPage(), driver = createDriver(page, url, folder, "en"); page.setDefaultTimeout(10000);
await page.goto(url); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(8000);
await driver.focus("plan"); await driver.arm("w"); await driver.enter("0,-3"); await page.waitForTimeout(3000);
await page.evaluate(() => { window.wire = []; });
await page.evaluate(() => { window.noticed = []; new MutationObserver(() => { if (/changed while/u.test(document.body.innerText) && !window.noticed.length) window.noticed.push(Math.round(performance.now())); }).observe(document.body, { subtree: true, childList: true, characterData: true }); });
await driver.enter("4<0"); await page.waitForTimeout(4000);
const wire = await page.evaluate(() => window.wire), notice = await page.evaluate(() => window.noticed[0] ?? 0);
writeFileSync(join(folder, "wire.json"), JSON.stringify(wire, null, 1));
console.log(`notice at ${notice - (wire[0]?.at ?? 0)} ms, ${wire.length} messages`);
for (const row of wire.filter((row) => row.way === "out" && row.at - wire[0].at < 280)) console.log(`${row.at - wire[0].at} out ${/requestId (\S+)/u.exec(row.text)?.[1]} ${/kind turn|job\S*|completion\S*|continu\S*/iu.exec(row.text)?.[0]} ${row.hit.join(",")}`);
const stale = wire.find((row) => row.hit.includes("interactive-job.stale"));
console.log("STALE", /requestId (\S+)/u.exec(stale.text)?.[1], stale.text.slice(stale.text.indexOf("uiPatches"), stale.text.indexOf("uiPatches") + 1500));
await browser.close();
