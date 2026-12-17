/** 🔬️ Worker CPU profile of the PNG export: launches chromium with a debugging port, drives Command > Transfer > exportPng and profiles every worker target through raw CDP.
 * Usage: bun claude-layout-png-worker-profile.mjs   (env: SEMIO_PROBE_URL, SEMIO_PROFILE_SECONDS, PLAYWRIGHT_BROWSERS_PATH)
 */
import { chromium } from "playwright";

const url = process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:60001/?plugin=layout";
const seconds = Number(process.env.SEMIO_PROFILE_SECONDS ?? 20);
const port = 9333;
const browser = await chromium.launch({ channel: "chromium", headless: true, args: [`--remote-debugging-port=${port}`, "--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--enable-unsafe-swiftshader"] });
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 } })).newPage();
await page.goto(url, { waitUntil: "domcontentloaded", timeout: 170000 });
await page.waitForTimeout(9000);
const version = await (await fetch(`http://127.0.0.1:${port}/json/version`)).json();
const ws = new WebSocket(version.webSocketDebuggerUrl);
await new Promise((resolve) => (ws.onopen = resolve));
let id = 0;
const pending = new Map();
const events = [];
ws.onmessage = (event) => { const message = JSON.parse(event.data); if (message.id && pending.has(message.id)) { pending.get(message.id)(message); pending.delete(message.id); } else events.push(message); };
const send = (method, params = {}, sessionId) => new Promise((resolve) => { const n = ++id; pending.set(n, resolve); ws.send(JSON.stringify({ id: n, method, params, ...(sessionId ? { sessionId } : {}) })); });
const targets = (await send("Target.getTargets")).result.targetInfos.filter((t) => t.type === "worker" || t.type === "shared_worker");
console.log("targets", targets.map((t) => `${t.type}:${t.url.slice(-50)}`));
const sessions = [];
for (const t of targets) { const r = await send("Target.attachToTarget", { targetId: t.targetId, flatten: true }); const sid = r.result?.sessionId; if (!sid) continue; await send("Profiler.enable", {}, sid); await send("Profiler.setSamplingInterval", { interval: 500 }, sid); await send("Profiler.start", {}, sid); sessions.push([t, sid]); }
await page.locator('[data-tab-id="framework.category.command"]:visible, [id="framework.category.command"]').first().click({ force: true });
await page.waitForTimeout(800);
await page.locator('[id="command.category.transfer"]').first().click({ force: true });
await page.waitForTimeout(800);
console.log("clicking exportPng");
await page.locator('[id$="#editor.exportPng"]').first().click({ force: true });
await page.waitForTimeout(seconds * 1000);
for (const [t, sid] of sessions) {
  const profile = (await send("Profiler.stop", {}, sid)).result?.profile;
  if (!profile) continue;
  const byId = new Map(profile.nodes.map((n) => [n.id, n]));
  const self = new Map();
  profile.samples.forEach((nodeId, k) => { const n = byId.get(nodeId); const key = `${n.callFrame.functionName || "(anon)"} ${n.callFrame.url.split("/").slice(-1)[0].slice(0, 50)}:${n.callFrame.lineNumber}`; self.set(key, (self.get(key) ?? 0) + (profile.timeDeltas[k] ?? 0)); });
  const total = [...self.values()].reduce((a, b) => a + b, 0);
  const idle = self.get("(idle) :-1") ?? 0;
  console.log(`PROFILE ${t.url.slice(-60)} total=${(total / 1e6).toFixed(1)}s idle=${(idle / 1e6).toFixed(1)}s`);
  const byFile = new Map();
  profile.samples.forEach((nodeId, k) => { const n = byId.get(nodeId); const f = n.callFrame.url.split("/").slice(-1)[0].split("?")[0].slice(0, 60) || n.callFrame.functionName; byFile.set(f, (byFile.get(f) ?? 0) + (profile.timeDeltas[k] ?? 0)); });
  console.log("  BY FILE", [...byFile.entries()].sort((a, b) => b[1] - a[1]).slice(0, 8).map(([f, v]) => `${f}=${(v / 1e6).toFixed(1)}s`).join(" "));
  console.log("  JS ONLY", [...self.entries()].filter(([k]) => !k.includes("wasm-function")).sort((a, b) => b[1] - a[1]).slice(0, 10).map(([k, v]) => `${(v / 1e6).toFixed(2)}s ${k}`).join(" | "));
  for (const [k, v] of [...self.entries()].sort((a, b) => b[1] - a[1]).slice(0, 3)) console.log(`  ${(v / 1e6).toFixed(2)}s ${k}`);
}
await browser.close();
process.exit(0);
