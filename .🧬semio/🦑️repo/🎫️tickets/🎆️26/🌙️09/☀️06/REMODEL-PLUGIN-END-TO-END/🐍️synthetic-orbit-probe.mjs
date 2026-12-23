/** ⏱️ Synthetic-orbit import probe: records the document-import status over time and CPU-profiles every worker over CDP. Usage (repo root): node <this file>; env MINUTES, PROFILE_EVERY, PROBE_URL, PROBE_OUT. */
import { chromium } from "playwright";
import { mkdirSync, writeFileSync, appendFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const out = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", process.env.PROBE_OUT ?? "orbit-probe");
mkdirSync(out, { recursive: true });
const port = 9000 + Math.floor(Math.random() * 900);
const browser = await chromium.launch({ headless: true, channel: process.env.PROBE_CHANNEL ?? "chrome", args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--use-angle=metal", `--remote-debugging-port=${port}`] });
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
    log(`attached ${targetInfo.type} ${targetInfo.url.slice(-90)}`);
    send("Target.setAutoAttach", attach, sessionId);
  }
  if (message.method === "Target.detachedFromTarget") targets.delete(message.params.sessionId);
};

const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 } })).newPage();
if (process.env.PROBE_DIAGNOSTICS) await page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
page.on("console", (m) => log(`console ${m.type()} ${m.text().slice(0, 600)}`));
page.on("pageerror", (e) => log(`pageerror ${String(e).slice(0, 2000)}`));
await page.goto(process.env.PROBE_URL ?? "http://127.0.0.1:60345/?example=synthetic-orbit", { waitUntil: "commit", timeout: 120000 });
const { targetInfos } = await send("Target.getTargets");
for (const info of targetInfos.filter((t) => t.type === "page")) {
  const { sessionId } = await send("Target.attachToTarget", { targetId: info.targetId, flatten: true });
  await send("Target.setAutoAttach", attach, sessionId);
}

const profile = async (tag, seconds) => {
  const sessions = [...targets].filter(([, info]) => info.type !== "iframe");
  await Promise.all(sessions.map(async ([sessionId]) => { await send("Profiler.enable", {}, sessionId); await send("Profiler.setSamplingInterval", { interval: 1000 }, sessionId); await send("Profiler.start", {}, sessionId); }));
  await new Promise((resolve) => setTimeout(resolve, seconds * 1000));
  await Promise.all(sessions.map(async ([sessionId, info], index) => {
    const result = await Promise.race([send("Profiler.stop", {}, sessionId), new Promise((resolve) => setTimeout(() => resolve({}), 30000))]);
    if (result.profile) writeFileSync(join(out, `${tag}-${index}-${info.type}.cpuprofile`), JSON.stringify(result.profile));
    else log(`no profile ${tag} ${info.type}`);
  }));
};

const status = () => page.evaluate(() => ({
  bars: [...document.querySelectorAll("[role=progressbar], progress")].map((e) => `${e.getAttribute("aria-valuenow") ?? e.value}/${e.getAttribute("aria-valuemax") ?? e.max} ${e.getAttribute("aria-valuetext") ?? ""} ${e.getAttribute("aria-label") ?? ""}`),
  text: document.body.innerText.replace(/\s+/g, " ").slice(0, 500),
  surfaces: document.querySelectorAll("[data-surface-id] canvas").length,
}));

const minutes = Number(process.env.MINUTES ?? 2);
const every = Number(process.env.PROFILE_EVERY ?? 60);
let last = "", nextProfile = 15, profiles = 0, profiling = Promise.resolve();
while ((Date.now() - started) / 60000 < minutes) {
  const s = await Promise.race([status().catch(() => "navigating"), new Promise((resolve) => setTimeout(() => resolve("main thread unresponsive"), 4000))]);
  const line = JSON.stringify(s);
  if (line !== last) log(`status ${line}`), (last = line);
  if (Number(at()) >= nextProfile) { nextProfile += every; await profiling; profiling = profile(`p${profiles++}`, 10); }
  await new Promise((resolve) => setTimeout(resolve, 1000));
}
await profiling;
await page.screenshot({ path: join(out, "final.png") }).catch(() => {});
socket.close();
await browser.close();
