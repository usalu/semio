/** ⏱️ Profiles one FEM boot in headless Chromium: console timeline, per-request network bytes and time (CDP, workers included), compile/instantiate counts and the Model window readiness. Usage: node fem-boot-profile.mjs <url> <seconds> <tag> */
import { writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const [url = "http://127.0.0.1:6087/", seconds = "90", tag = "boot"] = process.argv.slice(2);
const out = name => fileURLToPath(new URL(`./🗑️generated/boot/${tag}-${name}`, import.meta.url));
const browser = await chromium.launch();
const started = Date.now();
const stamp = () => ((Date.now() - started) / 1000).toFixed(2);
const lines = [], net = new Map();
try {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1000 } });
  await context.addInitScript(() => {
    const count = (globalThis.__wasm = { compile: 0, compileStreaming: 0, instantiate: 0, bytes: 0, log: [] });
    const wrap = (name, after) => { const original = WebAssembly[name]; if (!original) return; WebAssembly[name] = function (...args) { const t = performance.now(); count[name]++; const result = original.apply(this, args); const done = () => count.log.push([name, Math.round(t), Math.round(performance.now() - t)]); if (result?.then) result.then(done, done); else done(); return result; }; };
    wrap("compile"); wrap("compileStreaming"); wrap("instantiate");
  });
  const page = await context.newPage();
  const attach = async (target, label) => {
    const session = await context.newCDPSession(target).catch(() => null);
    if (!session) return;
    await session.send("Network.enable").catch(() => {});
    session.on("Network.responseReceived", e => { const r = net.get(e.requestId) ?? {}; net.set(e.requestId, { ...r, label, url: e.response.url, status: e.response.status, encoding: e.response.headers["content-encoding"] ?? "", type: e.response.headers["content-type"] ?? "", fromCache: e.response.fromDiskCache || e.response.fromServiceWorker, t0: e.response.timing?.requestTime, tRecv: Number(stamp()) }); });
    session.on("Network.requestWillBeSent", e => { const r = net.get(e.requestId) ?? {}; net.set(e.requestId, { ...r, label, url: e.request.url, tReq: Number(stamp()) }); });
    session.on("Network.loadingFinished", e => { const r = net.get(e.requestId) ?? {}; net.set(e.requestId, { ...r, encoded: e.encodedDataLength, tDone: Number(stamp()) }); });
    session.on("Network.dataReceived", e => { const r = net.get(e.requestId) ?? {}; net.set(e.requestId, { ...r, data: (r.data ?? 0) + e.dataLength }); });
  };
  await attach(page, "page");
  const workers = [];
  page.on("worker", worker => {
    const entry = { url: decodeURIComponent(worker.url()).slice(-60), created: Number(stamp()), wasm: null };
    workers.push(entry);
    worker.evaluate(() => {
      const count = (globalThis.__wasm = { compile: 0, compileStreaming: 0, instantiate: 0, log: [] });
      for (const name of ["compile", "compileStreaming", "instantiate"]) { const original = WebAssembly[name]; WebAssembly[name] = function (...args) { const t = performance.now(); count[name]++; const result = original.apply(this, args); const done = () => count.log.push([name, Math.round(t), Math.round(performance.now() - t), args[0]?.byteLength ?? (args[0] instanceof Promise ? "resp" : typeof args[0])]); result.then(done, done); return result; }; }
    }).catch(() => {});
    entry.worker = worker;
  });
  const requests = [];
  context.on("request", request => { if (/\.wasm|\.bin|\.json$|shard-worker|\.d\.ts/.test(request.url()) && !/\.json\?/.test(request.url())) requests.push({ request, t: Number(stamp()) }); });
  const finished = [];
  context.on("requestfinished", async request => { if (requests.some(r => r.request === request)) { const sizes = await request.sizes().catch(() => ({})); const response = await request.response(); finished.push({ url: decodeURIComponent(request.url()).slice(-70), tStart: requests.find(r => r.request === request).t, tDone: Number(stamp()), status: response?.status(), encoding: response?.headers()["content-encoding"] ?? "", ctype: response?.headers()["content-type"], cache: response?.headers()["cache-control"], body: sizes.responseBodySize, transferred: sizes.responseBodySize }); } });
  context.on("serviceworker", w => lines.push(`${stamp()}s serviceworker ${w.url()}`));
  page.on("console", message => lines.push(`${stamp()}s ${message.type()} ${message.text().slice(0, 600)}`));
  page.on("pageerror", error => lines.push(`${stamp()}s pageerror ${error.message.slice(0, 600)}`));
  const cdp = await context.newCDPSession(page);
  await cdp.send("Target.setAutoAttach", { autoAttach: true, waitForDebuggerOnStart: false, flatten: true });
  await cdp.send("Network.enable");
  cdp.on("Target.attachedToTarget", async e => { lines.push(`${stamp()}s target ${e.targetInfo.type} ${e.targetInfo.url.slice(0, 120)}`); });
  cdp.on("Network.responseReceived", e => { const r = net.get("p" + e.requestId) ?? {}; net.set("p" + e.requestId, { ...r, label: "page", url: e.response.url, status: e.response.status, encoding: e.response.headers["content-encoding"] ?? "", tRecv: Number(stamp()) }); });
  cdp.on("Network.requestWillBeSent", e => { const r = net.get("p" + e.requestId) ?? {}; net.set("p" + e.requestId, { ...r, label: "page", url: e.request.url, tReq: Number(stamp()) }); });
  cdp.on("Network.loadingFinished", e => { const r = net.get("p" + e.requestId) ?? {}; net.set("p" + e.requestId, { ...r, encoded: e.encodedDataLength, tDone: Number(stamp()) }); });
  const milestones = {};
  const mark = (name) => { if (!(name in milestones)) milestones[name] = Number(stamp()); };
  await page.goto(url, { waitUntil: "commit", timeout: 120000 }); mark("commit");
  page.on("domcontentloaded", () => mark("domcontentloaded")); page.on("load", () => mark("load"));
  const deadline = Date.now() + Number(seconds) * 1000;
  while (Date.now() < deadline) {
    const state = await page.evaluate(() => {
      const text = document.body?.innerText ?? "";
      return { len: text.length, hasModel: /Model/.test(text), pending: /Pending/.test(text), results: /Results/.test(text), wasm: globalThis.__wasm && { c: globalThis.__wasm.compile, cs: globalThis.__wasm.compileStreaming, i: globalThis.__wasm.instantiate } };
    }).catch(() => null);
    if (state?.hasModel) mark("modelWindow");
    if (state?.results) mark("resultsCaption");
    if (state?.results && !state.pending) { mark("resultsSolved"); await page.waitForTimeout(500); break; }
    await page.waitForTimeout(250);
  }
  const workerWasm = [];
  for (const w of workers) workerWasm.push({ url: w.url, created: w.created, wasm: await w.worker?.evaluate(() => globalThis.__wasm).catch(() => "gone") });
  const perf = await page.evaluate(() => ({ wasm: globalThis.__wasm, nav: performance.getEntriesByType("navigation")[0]?.toJSON(), res: performance.getEntriesByType("resource").map(r => [r.name.slice(-90), Math.round(r.startTime), Math.round(r.duration), r.transferSize, r.encodedBodySize, r.decodedBodySize]).filter(r => r[5] > 100000), paint: performance.getEntriesByType("paint").map(p => [p.name, Math.round(p.startTime)]) })).catch(e => ({ error: String(e) }));
  await page.screenshot({ path: out("shot.png") }).catch(() => {});
  writeFileSync(out("summary.json"), JSON.stringify({ url, milestones, perf, finished, workerWasm }, null, 1));
  writeFileSync(out("console.txt"), lines.join("\n"));
  console.log(JSON.stringify({ milestones, paint: perf.paint, finished, workerWasm }, null, 0));
} finally { await browser.close(); }
