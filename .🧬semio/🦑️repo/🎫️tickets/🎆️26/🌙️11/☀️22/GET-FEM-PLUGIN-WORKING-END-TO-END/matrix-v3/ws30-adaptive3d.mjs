import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
import { writeFile } from "node:fs/promises";
import { writeGuestTrace } from "./guest-trace.mjs";
const selected = APPS[process.argv[2] ?? "3d"];
const app = { ...selected, url: process.argv[4] ?? selected.url };
const browser = await chromium.launch({ headless: true });
const out = process.argv[5] ?? "ws30";
if (!/^[\w-]+$/.test(out)) throw Error("Run name must be within generated ticket output");
const output = "../🗑️generated/" + out;
const x = new Ctx(app, browser, { shots: output + "/shots" });
await x.init();
const diagnostics = process.env.FEM_GUEST_TRACE === "1";
const leanTrace = diagnostics && process.env.FEM_ADAPTIVE_LEAN_TRACE === "1";
const hostTrace = process.env.FEM_ADAPTIVE_HOST_TRACE === "1";
const panicTrace = process.env.FEM_ADAPTIVE_PANIC_TRACE === "1";
const rawWorkerLines = [];
let rawWorkerFault = false;
if (panicTrace) {
  await x.context.route(/(?:cli|semio_hub_fem_component)\.js(?:\?|$)/u, async route => {
    const path = decodeURIComponent(new URL(route.request().url()).pathname);
    const response = await route.fetch(); let source = await response.text();
    if (path.endsWith('/semio_hub_fem_component.js')) {
      const marker = 'memory0 = exports1.memory;';
      if (!source.includes(marker)) throw Error('FEM memory signature changed');
      source = source.replace(marker, marker + '\n    globalThis.__femDiagnosticMemory = memory0;');
    } else if (path.endsWith('/cli.js')) {
      const marker = 'write(contents) {\n            pending += decoder.decode(contents, { stream: true });';
      if (!source.includes(marker)) throw Error('WASI stream signature changed');
      source = source.replace(marker, 'write(contents) {\n            console.error("[FEM-RAW-STDIO]", new TextDecoder().decode(contents));\n            pending += decoder.decode(contents, { stream: true });');
    } else return route.fallback();
    await route.fulfill({ response, body: source });
  });
  x.page.on("worker", worker => worker.on("console", message => {
    const line = message.text();
    if (!line.includes("[FEM-RAW-STDIO]") && !line.includes("[FEM-FUNDED-FAULT]")) return;
    if (rawWorkerLines.length === 4_096) rawWorkerLines.shift();
    rawWorkerLines.push(line);
    if (/memory allocation of |panicked at|bytes failed|out of memory|numerical-(?:pcg|direct)|pcg-construction/i.test(line)) rawWorkerFault = true;
    if (rawWorkerFault) console.log("[raw-worker]", line);
  }));
}
let tracedBridge = false;
if (leanTrace) {
  await x.context.route(/bridge\.js(?:\?|$)/u, async route => {
    const path = decodeURIComponent(new URL(route.request().url()).pathname);
    if (!path.endsWith("/🏗️fem/🌉️bridge.js")) return route.fallback();
    const response = await route.fetch();
    const source = await response.text();
    const signature = "call = (side, iface, name, target, run, args) => {";
    if (!source.includes(signature)) throw Error("FEM guest trace recording signature changed");
    const trap = "trap: String(error?.message ?? error)";
    if (!source.includes(trap)) throw Error("FEM guest trace failure signature changed");
    let filtered = source.replace(signature, signature + "\n    if (side !== 'export' || !['startJob', 'stepJob', 'cancelJob', 'dropJob', 'acknowledgeJobOutput'].includes(name)) return run.apply(target, args);")
      .replace(trap, "trap: String(error?.stack ?? error?.message ?? error), memoryBytes: globalThis.__femDiagnosticMemory?.buffer.byteLength");
    if (panicTrace) {
      const completed = "entry.outcome = { ok: guestTraceValue(settled) };";
      const numericalStep = "const step = await funds.step(jobs, job, { ...control, held: heldOutput });";
      if (!filtered.includes(completed) || !filtered.includes(numericalStep)) throw Error("FEM numerical trace signatures changed");
      filtered = filtered.replace(completed, completed + " entry.memoryBytes = globalThis.__femDiagnosticMemory?.buffer.byteLength;")
        .replace(numericalStep, numericalStep + " if (job > 10000n && step.status === 'failed') console.debug('[FEM-FUNDED-FAULT]', String(job), new TextDecoder().decode(step.value?.subarray(0, 2048) ?? new Uint8Array()).replace(/[^ -~]/g, ' '));");
    }
    tracedBridge = true;
    await route.fulfill({ response, body: filtered });
  });
}
if (hostTrace) {
  await x.context.addInitScript(() => {
    window.femAdaptiveHostEvents = [];
    globalThis.femAdaptiveObserve = (label, effects) => {
      for (const effect of effects) {
        const id = effect.val?.job;
        if ((effect.tag === "spawn-job" || effect.tag === "cancel-job") && typeof id === "bigint" && id > 10000n) {
          window.femAdaptiveHostEvents.push({ label, effect: effect.tag, job: String(id), at: performance.now() });
        }
      }
    };
  });
  const inject = (source, signature, extra) => {
    if (!source.includes(signature) || source.indexOf(signature) !== source.lastIndexOf(signature)) throw Error("Adaptive host trace signature changed");
    return source.replace(signature, signature + "\n" + extra);
  };
  await x.context.route(/(?:handle-turn-drive|turn-settle)\/[^/?]+\.ts(?:\?|$)/u, async route => {
    const path = decodeURIComponent(new URL(route.request().url()).pathname);
    if (!path.includes("/🔌️PluginRuntime/")) return route.fallback();
    const response = await route.fetch();
    let source = await response.text();
    if (path.endsWith("/🚚️handle-turn-drive/🟦️.ts")) {
      source = inject(source, 'const routeHostEffects = (instanceId, effects, port, route = "other") => effects.filter((effect) => {', 'globalThis.femAdaptiveObserve?.("route:" + route, [effect]);');
    } else if (path.endsWith("/🔁️turn-settle/🟦️.ts")) {
      source = inject(source, "results.push(continued);", 'globalThis.femAdaptiveObserve?.("turn:" + (call?.label ?? "unowned"), continued.effects);');
      const cancellation = 'if (cancelled()) throw cancellation.signal.reason ?? new Error("staging.cancelled");';
      if (!source.includes(cancellation)) throw Error("Adaptive refresh cancellation signature changed");
      source = source.replace(cancellation, 'if (cancelled()) { globalThis.femAdaptiveObserve?.("cancelled:" + (call?.label ?? "unowned"), results.flatMap((result) => result.effects)); throw cancellation.signal.reason ?? new Error("staging.cancelled"); }');
    } else return route.fallback();
    await route.fulfill({ response, body: source });
  });
}
const t0 = Date.now(); const stamp = () => Math.round((Date.now() - t0) / 1000) + "s";
x.page.on("console", m => { const t = m.text(); if (/panic|unreachable|error|fault|refus|exhaust|abort|stage|STOCK/i.test(t) && !/g3d-probe|GL Driver/.test(t)) console.log("[c]", stamp(), m.type(), t.slice(0, 300)); });
x.page.on("pageerror", e => console.log("[pageerror]", stamp(), String(e).slice(0, 300)));
const sleep = ms => new Promise(r => setTimeout(r, ms));
const dim = app.dim;
try {
  await x.boot(300000);
  if (leanTrace && !tracedBridge) throw Error("The browser did not load the FEM bridge through the trace route");
  await x.openWorkbench().catch(() => {});
  await x.panel("Settings", true); await sleep(2000); await sleep(1500);
  const tg = x.page.locator(`[id$="fem${dim}d-play-mesh.adaptive-enabled.control"]`).first();
  const settingsFirst = process.env.FEM_ADAPTIVE_SETTINGS_FIRST === "1";
  if (!settingsFirst) { await tg.click(); await sleep(500); }
  for (const [l, v] of [["Target Error (%)", "1"], ["Adaptive Iterations", "2"]]) { const f = x.page.getByRole("spinbutton", { name: l, exact: true }).first(); await f.fill(v); await f.press("Enter"); }
  if (settingsFirst) await tg.click();
  console.log("adaptive on", stamp());
  const limit = Number(process.argv[3] ?? 900) * 1000; const tm = Date.now(); let last = "";
  const from = x.mark();
  let stopped = false;
  let publishedHistory = "";
  while (Date.now() - tm < limit) {
    await sleep(15000); const t = await x.text(); const k = t.indexOf("Adaptive Passes"); const hist = k < 0 ? "no history" : t.slice(k, k + 260).replace(/\n+/g, " | ");
    const cap = await x.caption(); const key = hist + cap;
    if (key !== last) { console.log(stamp(), JSON.stringify(cap), hist); last = key; }
    if (/Stopped Because \| (Target|Pass|Element|No element)/.test(hist)) {
      stopped = true;
      publishedHistory = hist;
      console.log("STOPPED", stamp());
      break;
    }
    const fault = diagnostics && x.logs.slice(from).find(({ text }) => /wasm trap|panicked at|unreachable instruction|out of memory/i.test(text));
    if (fault || rawWorkerFault) { console.log("WORKER FAULT", stamp(), fault?.text ?? rawWorkerLines.slice(-6).join(" ")); break; }
  }
  await x.panel("Tasks", true); await sleep(2500); const t = await x.text(); const k = t.lastIndexOf("Tasks"); console.log("TASKS", JSON.stringify(t.slice(Math.max(0, k - 40), k + 700)));
  const passes = Array.from(publishedHistory.matchAll(/Pass (\d+)\/(\d+) \| ([\d,]+) elements, error: ([\d.]+) %/gu), ([, pass, limit, elements, error]) => ({
    pass: Number(pass), limit: Number(limit), elements: Number(elements.replaceAll(",", "")), error: Number(error),
  }));
  const twoRefinements = passes.length === 3 && passes.every((row, index) => row.pass === index && row.limit === 2)
    && passes[1].elements > passes[0].elements && passes[2].elements > passes[1].elements && passes[2].error < passes[0].error
    && /Target Error \| 1 %/u.test(publishedHistory);
  if (diagnostics) await writeFile(output + "/result.json", JSON.stringify({ stopped, twoRefinements, elapsedMs: Date.now() - tm, history: publishedHistory, passes }, null, 2));
  if (diagnostics && (!stopped || (settingsFirst && dim === 3 && !twoRefinements))) process.exitCode = 1;
} finally {
  if (diagnostics) {
    await writeGuestTrace(x.page, output + "/guest-trace.json").catch(error => console.error("Guest trace unavailable", error.message));
    await writeFile(output + "/console.json", JSON.stringify(x.logs, null, 2));
  }
  if (panicTrace) await writeFile(output + "/raw-worker-stdio.json", JSON.stringify(rawWorkerLines, null, 2));
  if (hostTrace) {
    const events = await x.page.evaluate(() => window.femAdaptiveHostEvents ?? []);
    await writeFile(output + "/host-effects.json", JSON.stringify(events, null, 2));
  }
  await browser.close();
}
