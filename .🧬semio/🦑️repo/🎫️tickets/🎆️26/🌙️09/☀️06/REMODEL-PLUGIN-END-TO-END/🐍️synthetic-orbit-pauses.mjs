/** ⏸️ Pauses the busy shard worker over CDP and records each wasm frame (function index and code offset), to find which frame of a stuck turn loops. Usage (repo root): node <this file>; env PROBE_URL, PROBE_OUT, PAUSES. */
import { chromium } from "playwright";
import { mkdirSync, writeFileSync, appendFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const out = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", process.env.PROBE_OUT ?? "orbit-pauses");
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
const events = [];
socket.onmessage = ({ data }) => {
  const message = JSON.parse(data);
  if (message.method === "Debugger.paused") events.push({ sessionId: message.sessionId, frames: message.params.callFrames });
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
await page.goto(process.env.PROBE_URL ?? "http://127.0.0.1:60345/?example=demo-session", { waitUntil: "commit", timeout: 120000 });
const { targetInfos } = await send("Target.getTargets");
for (const info of targetInfos.filter((t) => t.type === "page")) {
  const { sessionId } = await send("Target.attachToTarget", { targetId: info.targetId, flatten: true });
  await send("Target.setAutoAttach", attach, sessionId);
}

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
await sleep(12000);
const within = (promise, ms) => Promise.race([promise, sleep(ms).then(() => ({ timeout: true }))]);
let busy;
for (const [sessionId, info] of targets) {
  if (!info.url.includes("shard-worker")) continue;
  await send("Profiler.enable", {}, sessionId); await send("Profiler.start", {}, sessionId); await sleep(1500);
  const { profile } = await send("Profiler.stop", {}, sessionId);
  const idle = profile.nodes.filter((n) => ["(idle)", "(program)"].includes(n.callFrame.functionName)).reduce((sum, n) => sum + (n.hitCount ?? 0), 0);
  if (idle < profile.samples.length / 2) busy = sessionId;
}
if (!busy) throw new Error("no busy shard worker");
log(`debugger ${JSON.stringify(await within(send("Debugger.enable", {}, busy), 90000)).slice(0, 80)}`);
const stop = async (seen, ms) => { for (let t = 0; t < ms / 10 && events.length === seen; t++) await sleep(10); return events.length > seen ? events.at(-1) : undefined; };
let seen = events.length;
send("Debugger.pause", {}, busy);
const first = await stop(seen, 30000);
const frames = first.frames.map((f) => ({ name: f.functionName, location: f.location }));
await send("Debugger.resume", {}, busy);
for (const { name, location } of [...frames].reverse()) {
  const set = await send("Debugger.setBreakpoint", { location }, busy);
  if (set.error) { log(`breakpoint ${name} refused ${JSON.stringify(set.error)}`); continue; }
  let hits = 0;
  const began = Date.now();
  seen = events.length;
  while (Date.now() - began < 4000 && hits < 200) {
    const event = await stop(seen, 4000 - (Date.now() - began));
    if (!event) break;
    hits += 1;
    seen = events.length;
    send("Debugger.resume", {}, busy);
  }
  await send("Debugger.removeBreakpoint", { breakpointId: set.breakpointId }, busy);
  log(`site ${name}@${location.columnNumber} hits=${hits} in ${Date.now() - began}ms`);
}
socket.close();
await browser.close();
