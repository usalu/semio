// Usage: node 🧪️shell-chrome-probe.mjs <this folder>/🧪️shell-tab-labels.mjs <port> [fix] [screenshot prefix]
import { spawn } from "node:child_process";
import { writeFileSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
const [, , script, ...rest] = process.argv;
const profile = mkdtempSync(join(tmpdir(), "chrome-"));
const chrome = spawn("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "--no-first-run", "--disable-extensions", "--renderer-process-limit=1", "--js-flags=--max-old-space-size=600", "--hide-scrollbars", "about:blank"], { stdio: ["ignore", "ignore", "pipe"] });
const url = await new Promise((res) => { let b = ""; chrome.stderr.on("data", (d) => { b += d; const m = b.match(/ws:\/\/[^\s]+/); if (m) res(m[0]); }); });
const port = new URL(url).port;
const targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
const ws = new WebSocket(targets.find((t) => t.type === "page").webSocketDebuggerUrl);
await new Promise((r) => (ws.onopen = r));
let id = 0; const pending = new Map(); const logs = [];
ws.onmessage = (e) => { const m = JSON.parse(e.data); if (m.id) { pending.get(m.id)?.(m); pending.delete(m.id); } else if (m.method === "Runtime.exceptionThrown") logs.push(m.params.exceptionDetails.text); };
const send = (method, params = {}) => new Promise((res, rej) => { const n = ++id; pending.set(n, (m) => (m.error ? rej(new Error(m.error.message)) : res(m.result))); ws.send(JSON.stringify({ id: n, method, params })); });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const api = {
  send, sleep, logs,
  evaluate: async (expression) => { const r = await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true }); if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text); return r.result.value; },
  size: (width, height) => send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: width < 500 }),
  open: async (target, ready = "document.querySelectorAll('button[data-tab-id]').length>2") => { await send("Page.navigate", { url: target }); for (let i = 0; i < 120; i++) { await sleep(500); if (await api.evaluate(`!!(${ready})`).catch(() => false)) break; } await sleep(2500); },
  shot: async (path, clip) => { const r = await send("Page.captureScreenshot", { format: "png", ...(clip ? { clip: { ...clip, scale: 1 } } : {}) }); writeFileSync(path, Buffer.from(r.data, "base64")); },
};
await send("Runtime.enable"); await send("Page.enable");
try { await (await import(script)).default(api, rest); } finally { ws.close(); chrome.kill(); await sleep(500); rmSync(profile, { recursive: true, force: true }); }
