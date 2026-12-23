/** 🔥️ Starts the reconstruction of the synthetic-orbit example in headless Chrome, times every stage and takes a CPU profile of every worker over CDP during matching and dense stereo. Usage (repo root): node <this file>; env PROBE_URL, PROBE_OUT, PROBE_CORE (a core module served in place of the published one), PROBE_SECONDS, PROBE_JS_FLAGS, PROBE_PROFILE (stage name patterns, comma separated; empty takes none). */
import { chromium } from "playwright";
import { mkdirSync, readFileSync, writeFileSync, appendFileSync } from "node:fs";
import { createServer } from "node:http";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const out = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", process.env.PROBE_OUT ?? "shard-profile");
mkdirSync(out, { recursive: true });
const port = 9000 + Math.floor(Math.random() * 900);
const flags = process.env.PROBE_JS_FLAGS ? [`--js-flags=${process.env.PROBE_JS_FLAGS}`] : [];
const browser = await chromium.launch({ headless: true, channel: "chrome", args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--use-angle=metal", `--remote-debugging-port=${port}`, ...(process.env.PROBE_JS_FLAGS ? ["--no-sandbox"] : []), ...flags] });
const started = Date.now();
const at = () => ((Date.now() - started) / 1000).toFixed(1);
const log = (line) => appendFileSync(join(out, "log.txt"), `${at()} ${line}\n`);
const { webSocketDebuggerUrl } = await (await fetch(`http://127.0.0.1:${port}/json/version`)).json();
const socket = new WebSocket(webSocketDebuggerUrl);
await new Promise((resolve) => (socket.onopen = resolve));
let serial = 0;
const pending = new Map();
const targets = new Map();
const send = (method, params = {}, sessionId) => new Promise((resolve) => { const id = ++serial; pending.set(id, resolve); socket.send(JSON.stringify({ id, method, params, sessionId })); });
const attach = { autoAttach: true, waitForDebuggerOnStart: false, flatten: true };
socket.onmessage = ({ data }) => {
  const message = JSON.parse(data);
  if (message.id) return pending.get(message.id)?.(message.result ?? { error: message.error });
  if (message.method === "Target.attachedToTarget") {
    const { sessionId, targetInfo } = message.params;
    targets.set(sessionId, targetInfo);
    send("Target.setAutoAttach", attach, sessionId);
  }
  if (message.method === "Target.detachedFromTarget") targets.delete(message.params.sessionId);
};
const context = await browser.newContext({ viewport: { width: 1600, height: 1000 } });
if (process.env.PROBE_CORE) {
  const core = readFileSync(process.env.PROBE_CORE);
  const host = createServer((_, response) => response.writeHead(200, { "content-type": "application/wasm", "content-length": core.length, "access-control-allow-origin": "*", "cross-origin-resource-policy": "cross-origin" }).end(core)).listen(0, "127.0.0.1").unref();
  await new Promise((resolve) => host.once("listening", resolve));
  await context.route(/semio_hub_remodel_component\.core\.wasm/, (route) => { log(`served ${process.env.PROBE_CORE}`); return route.continue({ url: `http://127.0.0.1:${host.address().port}/core.wasm` }); });
}
const page = await context.newPage();
await page.goto(process.env.PROBE_URL ?? "http://127.0.0.1:60345/?example=synthetic-orbit", { waitUntil: "domcontentloaded", timeout: 120000 });
const { targetInfos } = await send("Target.getTargets");
for (const info of targetInfos.filter((t) => t.type === "page")) {
  const { sessionId } = await send("Target.attachToTarget", { targetId: info.targetId, flatten: true });
  await send("Target.setAutoAttach", attach, sessionId);
}
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const within = (promise, ms) => Promise.race([promise, sleep(ms).then(() => undefined)]);
for (let i = 0; i < 120; i++) { await sleep(500); if (await page.evaluate(() => document.documentElement.getAttribute("data-semio-os-ready"))) break; }
await sleep(8000);
await page.locator('[id="framework.category.tool"]').first().click({ force: true }).catch((e) => log(`category ${e}`));
await sleep(1500);
await page.evaluate(() => document.getElementById("framework.panelTab.framework.panel.toolRun")?.click());
await sleep(800);
await page.keyboard.press("Meta+Enter");
log("run started");

const profile = async (tag, seconds) => {
  const sessions = [...targets].filter(([, info]) => info.type === "worker" || info.type === "page");
  for (const [sessionId] of sessions) { await within(send("Profiler.enable", {}, sessionId), 5000); await within(send("Profiler.setSamplingInterval", { interval: 500 }, sessionId), 5000); await within(send("Profiler.start", {}, sessionId), 5000); }
  await sleep(seconds * 1000);
  let index = 0;
  for (const [sessionId, info] of sessions) {
    const result = await within(send("Profiler.stop", {}, sessionId), 30000);
    if (result?.profile) writeFileSync(join(out, `${tag}-${index++}-${info.type}.cpuprofile`), JSON.stringify({ ...result.profile, url: info.url }));
  }
  log(`profiled ${tag} ${index} targets`);
};

const wanted = (process.env.PROBE_PROFILE ?? "· Matching,· Dense").split(",").filter(Boolean);
const taken = new Set();
let last = "";
let logged = 0;
while (Date.now() - started < Number(process.env.PROBE_SECONDS ?? 420) * 1000) {
  await sleep(500);
  const row = await within(page.evaluate(() => [...document.querySelectorAll("[id]")].find((el) => /framework\.toolRun$/.test(el.id))?.innerText.replace(/\s+/g, " ").slice(0, 200) ?? ""), 4000);
  if (row === undefined) continue;
  const stage = row.replace(/\d+([.,]\d+)?/g, "#");
  if (stage !== last || Date.now() - logged > 5000) { log(`status ${row}`); last = stage; logged = Date.now(); }
  const hit = wanted.find((pattern) => !taken.has(pattern) && new RegExp(pattern, "i").test(row));
  if (hit) { taken.add(hit); await sleep(4000); await profile(hit.replace(/\W/g, ""), 12); }
  if (/Faulted|Finalize|Complete\b|Failed/.test(row)) break;
}
log("end");
await page.screenshot({ path: join(out, "final.png") }).catch(() => {});
socket.close();
await browser.close();
