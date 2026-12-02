import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";
import { chromium } from "playwright";
import { chromiumWebGpu } from "./browser-webgpu-launch.mjs";
import { saveFrameWorkerFaults, watchFrameWorkerFaults } from "./fem-wgpu-worker-faults.mjs";

const url = new URL(process.argv[2] ?? "http://127.0.0.1:6127/?plugin=fem2d");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(url.hostname));
const suffix = process.env.FEM_WGPU_RESULT_SUFFIX ?? "";
assert.match(suffix, /^[a-z0-9-]*$/u);
const stem = `fem-wgpu-submissions-by-label-${url.port}${suffix}`;
const generated = new URL("./🗑️generated/", import.meta.url);
const run = new URL(`${stem}.json`, generated);
const duration = Number(process.env.FEM_WGPU_OBSERVE_MS ?? 180000);
const diagnostics = process.env.FEM_WGPU_LATENCY_DIAGNOSTICS === "1";
const guestTrace = process.env.FEM_WGPU_GUEST_TRACE === "1";
const frameWireTrace = process.env.FEM_WGPU_FRAME_WIRE_TRACE === "1";
const control = process.env.FEM_WGPU_TAP_CONTROL;
assert.ok(Number.isInteger(duration) && duration > 0 && duration <= 300000);
const browser = await chromium.launch(chromiumWebGpu);
const page = await browser.newPage({ locale: "en-US", viewport: { width: 1440, height: 900 } });
const evidence = { url: url.href, consoleErrors: [], rendererResponses: [], traces: [], samples: [] };
page.context().on("response", response => {
  const path = new URL(response.url()).pathname;
  if (path.endsWith("semio-renderer-wgpu-component_bg.wasm")) {
    evidence.rendererResponses.push({status: response.status(), contentLength: Number(response.headers()["content-length"])});
  }
});
page.context().on("console", message => {
  const content = message.text();
  if (message.type() === "error") evidence.consoleErrors.push(content);
  if (diagnostics && /renderer frame transaction|world3d ingest|present stalled/u.test(content) && evidence.traces.length < 512) {
    evidence.traces.push(content);
  }
});
try {
  await watchFrameWorkerFaults(page, diagnostics);
  const pendingWorker = page.waitForEvent("worker", { predicate: worker => decodeURI(worker.url()).includes("frame-worker.js"), timeout: 50000 });
  await page.goto(url.href, { waitUntil: "domcontentloaded" });
  const worker = await pendingWorker;
  if (frameWireTrace) await worker.evaluate(async () => {
    const url = new URL("/renderer-modules/wgpu/semio-renderer-wgpu-component.js", location.href);
    const { BrowserRendererWorker } = await import(url.href);
    const prototype = BrowserRendererWorker.prototype;
    const counters = Object.create(null);
    const samples = [];
    const publications = [];
    globalThis.semioTestFrameWire = { counters, samples, publications };
    const stringify = JSON.stringify;
    JSON.stringify = function (value, ...options) {
      if (publications.length < 72 && Array.isArray(value) && typeof value[0]?.completed === "boolean" && value[0]?.uiScope?.kind) {
        publications.push({ wallMs: performance.now(), length: value.length, scopes: value.slice(0, 12).map(row => row.uiScope?.kind ?? null) });
      }
      return Reflect.apply(stringify, this, [value, ...options]);
    };
    for (const method of ["tick", "originalFrameOutputLength", "acknowledgeOriginalFrameOutput", "assetDecodeStep"]) {
      const original = prototype[method];
      if (typeof original !== "function") throw Error("Missing renderer frame wire export " + method);
      prototype[method] = function (...args) {
        const result = Reflect.apply(original, this, args);
        const key = method + ":" + String(result);
        const count = counters[key] = (counters[key] ?? 0) + 1;
        if (method === "tick" && (count === 1 || (count % 65536) === 0) && samples.length < 72) {
          samples.push({
            status: result, wallMs: performance.now(), sequence: String(args[1]),
            presentation: String(args[2]), items: args[6], fuel: String(args[11]),
            deadlineUs: String(args[12]), cancelled: args[13],
          });
        }
        return result;
      };
    }
  });
  if (guestTrace) await worker.evaluate(() => {
    globalThis.__semioGuestTrace = true;
    globalThis.semioTestGuestActors = new Set();
    const send = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (message, ...args) {
      if (message?.kind === "activate" && typeof message.actorId === "string") globalThis.semioTestGuestActors.add(message.actorId);
      return Reflect.apply(send, this, [message, ...args]);
    };
  });
  await worker.evaluate(() => {
    const calls = Object.create(null);
    const faults = [];
    const labels = Object.create(null);
    globalThis.semioTestGpuActivity = { calls, faults, labels };
    for (const [type, method] of [["GPUCanvasContext", "getCurrentTexture"], ["GPUDevice", "createCommandEncoder"], ["GPUCommandEncoder", "beginRenderPass"], ["GPUCommandEncoder", "finish"], ["GPUQueue", "submit"]]) {
      const prototype = globalThis[type]?.prototype;
      const call = prototype?.[method];
      if (typeof call !== "function") continue;
      const name = `${type}.${method}`;
      calls[name] = 0;
      prototype[method] = function (...args) {
        calls[name]++;
        if (method === "createCommandEncoder" || method === "beginRenderPass") {
          const label = `${method}:${String(args[0]?.label ?? "(unlabeled)")}`;
          if (Object.hasOwn(labels, label) || Object.keys(labels).length < 64) labels[label] = (labels[label] ?? 0) + 1;
        }
        try { return Reflect.apply(call, this, args); }
        catch (error) {
          if (faults.length < 20) faults.push({ name, message: String(error) });
          throw error;
        }
      };
    }
  });
  const start = Date.now();
  await page.locator("[data-semio-os-ready],[data-semio-os-error]").first().waitFor({ state: "attached", timeout: 90000 });
  for (const elapsed of [0, 10000, 30000, 60000, 120000, 180000, 240000, 300000].filter(value => value <= duration)) {
    await page.waitForTimeout(Math.max(0, start + elapsed - Date.now()));
    const activity = await worker.evaluate(() => globalThis.semioTestGpuActivity).catch(error => ({ unavailable: String(error) }));
    const frameWire = frameWireTrace ? await worker.evaluate(() => globalThis.semioTestFrameWire).catch(error => ({ unavailable: String(error) })) : undefined;
    const rendering = await page.evaluate(async ({control, inspectResults}) => {
      const host = window.semioWgpuIntrospection;
      const frame = JSON.parse(await host?.dumpFrameStats() || "null");
      const chrome = JSON.parse(await host?.dumpChrome() || "null");
      const results = inspectResults ? JSON.parse(await host?.dumpStructure(inspectResults) || "null") : undefined;
      return {
        ready: document.documentElement.dataset.semioOsReady, drawCalls: frame?.drawCalls,
        glyphCount: frame?.glyphCount, sceneDraws: frame?.sceneDraws, sceneInstances: frame?.sceneInstances,
        chromeGeneration: chrome?.generation, chromeHits: chrome?.hits?.length, chromeParked: chrome?.parked,
        control: control ? chrome?.hits?.find(hit => hit.controlId === control) : undefined,
        actions: control ? chrome?.actions?.slice(-16) : undefined, latency: frame?.frameLatency?.stageTotals,
        captions: results?.nodes?.map(node => node.text).filter(text => /Converged|Pending|Failure|Case:|Residual/u.test(text ?? "")).slice(0, 8),
      };
    }, {control, inspectResults: guestTrace ? `${url.searchParams.get("plugin")}-results` : undefined}).catch(error => ({ unavailable: String(error) }));
    if (rendering.control && !evidence.tap) {
      const [x, y, width, height] = rendering.control.rect;
      await page.mouse.click(x + width / 2, y + height / 2);
      evidence.tap = { control, elapsed: Date.now() - start };
    }
    evidence.samples.push({ elapsed: Date.now() - start, activity, rendering, frameWire });
    await writeFile(run, JSON.stringify(evidence, null, 2));
  }
  if (guestTrace) evidence.guest = await worker.evaluate(async () => {
    const actors = [...(globalThis.semioTestGuestActors ?? [])];
    const take = globalThis.__semioGuestTraceTake;
    const detail = /job|effect|settle|dirty/i;
    const candidates = [...new Set([...actors.filter(id => id.includes("fem")), ...Array.from({ length: 8 }, (_, id) => `fem#${id}`)])];
    const traces = typeof take === "function" ? await Promise.race([
      Promise.all(candidates.map(async actor => {
        const trace = await take(actor);
        if (!trace) return null;
        const counts = Object.create(null);
        const jobs = Object.create(null);
        const samples = [];
        const guestMessages = [];
        for (const call of trace?.calls ?? []) {
          const key = `${call.interface}.${call.function}`;
          const count = counts[key] = (counts[key] ?? 0) + 1;
          const job = call.interface === "jobs" ? call.args?.[0]?.$int : undefined;
          if (job) {
            const row = jobs[job] ??= {counts: Object.create(null), states: Object.create(null), outcomes: [], packets: []};
            row.counts[call.function] = (row.counts[call.function] ?? 0) + 1;
            const reply = call.outcome?.ok;
            if (reply?.outcome && !reply.outcome.$none) {
              const lifetime = reply.outcome.state ?? reply.outcome.tag ?? "unknown";
              row.states[lifetime] = (row.states[lifetime] ?? 0) + 1;
              if (lifetime !== "running") row.terminal = reply.outcome;
              if (row.outcomes.length < 12) row.outcomes.push(reply.outcome);
            }
            const bytes = reply?.chunk?.bytes?.$bytes;
            if (bytes && row.packets.length < 24) row.packets.push(atob(bytes).replace(/[^ -~]+/gu, " ").slice(0, 180));
          }
          if (key === "host.log" && guestMessages.length < 48) {
            const args = JSON.stringify(call.args);
            if (/fem2d|visual-job|spawn-job|solve/iu.test(args)) guestMessages.push(args.slice(0, 600));
          }
          if (detail.test(key) && count <= 4 && samples.length < 48) {
            samples.push({key, args: JSON.stringify(call.args).slice(0, 800), outcome: JSON.stringify(call.outcome).slice(0, 800)});
          }
        }
        return {actor, terms: counts, jobs, guestMessages, samples, truncated: trace?.truncated ?? null};
      })).then(found => found.filter(Boolean)),
      new Promise(resolve => setTimeout(() => resolve(null), 8000)),
    ]) : null;
    return {actors, recorder: typeof take, traces};
  }).catch(error => ({unavailable: String(error)}));
} finally {
  evidence.workerFaults = await saveFrameWorkerFaults(page, generated, stem);
  await writeFile(run, JSON.stringify(evidence, null, 2));
  await browser.close();
}
