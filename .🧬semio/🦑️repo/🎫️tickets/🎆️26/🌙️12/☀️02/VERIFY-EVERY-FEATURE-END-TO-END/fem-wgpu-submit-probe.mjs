import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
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
const routeTrace = process.env.FEM_WGPU_UI_ROUTE_TRACE === "1";
const routeProject = process.env.FEM_WGPU_UI_ROUTE_PROJECT === "1";
const receiptBacklog = process.env.FEM_WGPU_RECEIPT_BACKLOG === "1";
const testCopyBytes = Number(process.env.FEM_WGPU_TEST_COPY_BYTES ?? 0);
assert.ok(Number.isInteger(testCopyBytes) && (testCopyBytes === 0 || (testCopyBytes >= 4194304 && testCopyBytes < 2147483648)));
const traceExhaustion = process.env.FEM_WGPU_TEST_TRACE_EXHAUSTION === "1";
assert.ok(!traceExhaustion || testCopyBytes > 0, "the exhaustion trace uses explicit ticket-local stock");
const control = process.env.FEM_WGPU_TAP_CONTROL;
const overrideName=process.env.FEM_WGPU_WORKER_OVERRIDE;
if(overrideName)assert.match(overrideName,/^[a-z0-9-]+\.js$/u);
assert.ok(!overrideName||!(routeTrace||receiptBacklog||traceExhaustion));
const workerOverride=overrideName?await readFile(new URL(overrideName,generated)):undefined;
const workerExpected=workerOverride?createHash("sha256").update(workerOverride).digest("hex"):undefined;
const workerResponses=[];
assert.ok(Number.isInteger(duration) && duration > 0 && duration <= 600000);
const browser = await chromium.launch(chromiumWebGpu);
const page = await browser.newPage({ locale: "en-US", viewport: { width: 1440, height: 900 } });
const startedAt = performance.now();
const evidence = { url: url.href, consoleErrors: [], rendererResponses: [], traces: [], traceTimings: [], phaseTimings: [], copyTimings: [], samples: [] };
page.context().on("response", response => {
  const path = new URL(response.url()).pathname;
  if (path.endsWith("semio-renderer-wgpu-component_bg.wasm")) {
    evidence.rendererResponses.push({status: response.status(), contentLength: Number(response.headers()["content-length"])});
  }
  if(workerOverride&&decodeURI(path)==="/🎞️frame-worker.js/🟨️.js")workerResponses.push(response.body().then(body=>createHash("sha256").update(body).digest("hex")).catch(error=>`error:${String(error)}`));
});
page.context().on("console", message => {
  const content = message.text();
  if (diagnostics && /renderer frame copy (?:stage|unit)=/u.test(content)) {
    if (evidence.copyTimings.length === 256) evidence.copyTimings.shift();
    evidence.copyTimings.push({ wallMs: Math.round(performance.now() - startedAt), content });
  }
  if (content.startsWith("[TEST] original frame receipt ")) {
    evidence.originalReceiptRefusal = JSON.parse(content.slice("[TEST] original frame receipt ".length));
  }
  if (message.type() === "error") evidence.consoleErrors.push(content);
  if (diagnostics && /wgpu-shell refresh/u.test(content) && evidence.traceTimings.length < 120) {
    evidence.traceTimings.push({ wallMs: Math.round(performance.now() - startedAt), content });
  }
  if (diagnostics && /frame build admitted|renderer frame (?:preparation|transaction complete)|renderer frame transaction .*? turns=1\b|renderer frame transaction .*? superseded=|present stalled/u.test(content) && evidence.phaseTimings.length < 200) {
    evidence.phaseTimings.push({ wallMs: Math.round(performance.now() - startedAt), content });
  }
  if (diagnostics && /renderer frame transaction|world3d ingest|present stalled|frame build admitted|interaction checkout|start_dispatch deferred|presented input|wgpu-shell (?:render|settle pump|refresh)/u.test(content) && evidence.traces.length < 768) {
    evidence.traces.push(content);
  }
});
try {
  await watchFrameWorkerFaults(page, diagnostics);
  if(workerOverride)await page.route(url=>decodeURI(url.pathname)==="/🎞️frame-worker.js/🟨️.js",route=>route.fulfill({status:200,contentType:"application/javascript",body:workerOverride}));
  if (testCopyBytes) await page.route(url => decodeURI(url.pathname).endsWith("/🧵️renderer-work/🔣️stock.json"), async route => {
    const response = await route.fetch();
    const source = await response.text();
    const stock = '"maximumCopyBytes":2147483648';
    assert.equal(source.split(stock).length, 2, "one test-local operation stock declaration");
    evidence.testOperationCopyStock = testCopyBytes;
    await route.fulfill({ response, body: source.replace(stock, '"maximumCopyBytes":' + testCopyBytes) });
  });
  if (routeTrace || receiptBacklog || traceExhaustion) await page.route(url => decodeURI(url.pathname) === "/🎞️frame-worker.js/🟨️.js", async route => {
    const response = await route.fetch();
    const source = await response.text();
    const point = "this.#surfaces.set(surfaceId, surface);";
    const wake = "function publishBackgroundRevisionV1(instanceId, before, after, live, publish, wake) {";
    assert.equal(source.split(point).length, 2, "one owned UI route publication site");
    assert.equal(source.split(wake).length, 2, "one body refresh publication site");
    const trace = `
      if (surfaceId === "fem2d-results") {
        const traces = globalThis.semioTestResultRoute ??= [];
        if (traces.length < 48) traces.push({
          wallMs: performance.now(), surfaceId, previousRevision, revision: surface.view.revision,
          bodyRevision: this.#bodyRevision, source: new Error().stack.split("\\n").slice(1, 8),
        });
      }
    `;
    const traceWake = `
      if (after > before) {
        const wakes = globalThis.semioTestBodyWake ??= [];
        if (wakes.length < 48) wakes.push({ wallMs: performance.now(), instanceId, before, after, live });
      }
    `;
    let instrumented = source.replace(point, point + trace).replace(wake, wake + traceWake);
    if (routeProject) {
      const closed = "await this.#closeIntake(intake);\n    }\n    const accepted = [];";
      assert.equal(instrumented.split(closed).length, 2, "one accepted UI intake close");
      const read = `
        if (surfaceId === "fem2d-results" && surface.view.revision >= 4 && globalThis.semioTestAcceptedResult === undefined) {
          try {
            const projected = await this.project(surfaceId);
            const text = JSON.stringify(projected?.document ?? null);
            globalThis.semioTestAcceptedResult = {
              wallMs: performance.now(), revision: projected?.document?.revision,
              captions: Array.from(text.matchAll(/(?:Converged|Pending|Failure|Residual)[^"\\\\]{0,156}/gu), ([caption]) => caption).slice(0, 12),
            };
          } catch (error) {
            globalThis.semioTestAcceptedResult = { error: String(error) };
          }
        }
      `;
      instrumented = instrumented.replace(closed, "await this.#closeIntake(intake);" + read + closed.slice("await this.#closeIntake(intake);".length));
    }
    if (receiptBacklog) {
      const receive = "this.#returned = this.#returned.then(() => this.owner.receive(this.admission, receipt));";
      const enqueued = "this.#queued.push(receipt);";
      const acknowledged = "this.#inflight = [];";
      if (instrumented.includes(receive)) {
        assert.equal(instrumented.split(receive).length, 2, "one ordered frame receipt return route");
        instrumented = instrumented.replace(receive, `
          const backlog = globalThis.semioTestOriginalReceipts ??= { enqueued: 0, acknowledged: 0, peak: 0 };
          backlog.enqueued++;
          backlog.peak = Math.max(backlog.peak, backlog.enqueued - backlog.acknowledged);
          this.#returned = this.#returned.then(() => this.owner.receive(this.admission, receipt)).then(() => { backlog.acknowledged++; });
        `);
      } else {
        assert.equal(instrumented.split(enqueued).length, 2, "one bounded receipt admission site");
        assert.equal(instrumented.split(acknowledged).length, 2, "one bounded receipt acknowledgement site");
        instrumented = instrumented.replace(enqueued, `
          ${enqueued}
          const backlog = globalThis.semioTestOriginalReceipts ??= { enqueued: 0, acknowledged: 0, peak: 0 };
          backlog.enqueued++;
          backlog.peak = Math.max(backlog.peak, this.pending);
        `).replace(acknowledged, `
          globalThis.semioTestOriginalReceipts.acknowledged += this.#inflight.length;
          ${acknowledged}
        `);
      }
    }
    if (traceExhaustion) {
      const lowWater = "this.source.lowWater && !this.#outputAcknowledgement";
      const receiptRefusal = "this.#receiptFailure = original;";
      assert.equal(instrumented.split(lowWater).length, 2, "one original stock renewal decision");
      assert.equal(instrumented.split(receiptRefusal).length, 2, "one original frame receipt refusal");
      const witness = `console.log("[TEST] original frame receipt " + JSON.stringify({
        operation: String(turn.input.operation), generation: String(turn.input.generation), epoch: String(turn.input.epoch),
        issued: turn.input.grant, spent: receipt.spent, fuel: turn.fuel, workUnitsSpent: receipt.workUnitsSpent,
      }));`;
      instrumented = instrumented.replace(lowWater, "false && " + lowWater)
        .replace(receiptRefusal, witness + receiptRefusal);
    }
    await route.fulfill({ response, body: instrumented });
  });
  const pendingWorker = page.waitForEvent("worker", { predicate: worker => decodeURI(worker.url()).includes("frame-worker.js"), timeout: 50000 });
  await page.goto(url.href, { waitUntil: "domcontentloaded" });
  const worker = await pendingWorker;
  if (frameWireTrace) await worker.evaluate(async watchSuccession => {
    const url = new URL("/renderer-modules/wgpu/semio-renderer-wgpu-component.js", location.href);
    const { BrowserRendererWorker } = await import(url.href);
    const prototype = BrowserRendererWorker.prototype;
    const counters = Object.create(null);
    const samples = [];
    const publications = [];
    const resultDocuments = [];
    const renewals = [];
    globalThis.semioTestFrameWire = { counters, samples, publications, resultDocuments, renewals };
    const stringify = JSON.stringify;
    JSON.stringify = function (value, ...options) {
      if (publications.length < 72 && Array.isArray(value) && typeof value[0]?.completed === "boolean" && value[0]?.uiScope?.kind) {
        publications.push({ wallMs: performance.now(), length: value.length, scopes: value.slice(0, 12).map(row => row.uiScope?.kind ?? null) });
      }
      const encoded = Reflect.apply(stringify, this, [value, ...options]);
      const document = value?.document;
      if (resultDocuments.length < 120 && typeof document?.surface === "string" && /^fem[23]d-results$/u.test(document.surface)) {
        const captions = Array.from(encoded.matchAll(/(?:Converged|Pending|Failure|Case:|Residual)[^"\\]{0,156}/gu), ([caption]) => caption).slice(0, 12);
        resultDocuments.push({ wallMs: performance.now(), surface: document.surface, revision: document.revision, captions });
      }
      return encoded;
    };
    const methods = ["tick", "originalFrameOutputLength", "acknowledgeOriginalFrameOutput", "assetDecodeStep"];
    if (watchSuccession) methods.push("succeedOriginalFrame");
    for (const method of methods) {
      const original = prototype[method];
      if (typeof original !== "function") throw Error("Missing renderer frame wire export " + method);
      prototype[method] = function (...args) {
        const result = Reflect.apply(original, this, args);
        const key = method + ":" + String(result);
        const count = counters[key] = (counters[key] ?? 0) + 1;
        if (method === "succeedOriginalFrame" && renewals.length < 128) {
          renewals.push({ wallMs: performance.now(), status: result, operation: String(args[0]),
            generation: String(args[1]), epoch: String(args[2]), copyBefore: args[4], successor: String(args[10]),
            successorCopy: args[12], spentCopy: String(this.originalFrameReceiptScalar(12)),
            refusal: this.originalFrameReceiptRefusal(),
          });
        }
        if (method === "tick" && (count === 1 || (count % 65536) === 0) && samples.length < 72) {
          samples.push({
            status: result, wallMs: performance.now(), sequence: String(args[1]),
            presentation: String(args[2]), items: args[6], copyBytes: args[7], fuel: String(args[11]),
            deadlineUs: String(args[12]), cancelled: args[13],
          });
        }
        return result;
      };
    }
  }, testCopyBytes > 0);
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
  for (const elapsed of [0, 10000, 30000, 60000, 120000, 180000, 240000, 300000, 360000, 420000, 480000, 540000, 600000].filter(value => value <= duration)) {
    await page.waitForTimeout(Math.max(0, start + elapsed - Date.now()));
    const activity = await worker.evaluate(() => globalThis.semioTestGpuActivity).catch(error => ({ unavailable: String(error) }));
    const frameWire = frameWireTrace ? await worker.evaluate(() => ({
      ...globalThis.semioTestFrameWire,
      resultRoute: globalThis.semioTestResultRoute,
      bodyWake: globalThis.semioTestBodyWake,
      acceptedResult: globalThis.semioTestAcceptedResult,
      receiptBacklog: globalThis.semioTestOriginalReceipts,
    })).catch(error => ({ unavailable: String(error) })) : undefined;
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
    }, {control, inspectResults: `${url.searchParams.get("plugin")}-results`}).catch(error => ({ unavailable: String(error) }));
    if (rendering.control && !evidence.tap) {
      const [x, y, width, height] = rendering.control.rect;
      await page.mouse.click(x + width / 2, y + height / 2);
      evidence.tap = { control, elapsed: Date.now() - start };
    }
    evidence.samples.push({ elapsed: Date.now() - start, activity, rendering, frameWire });
    await writeFile(run, JSON.stringify(evidence, null, 2));
    if (traceExhaustion && evidence.originalReceiptRefusal) break;
  }
  if (routeTrace) evidence.resultRoute = await worker.evaluate(() => globalThis.semioTestResultRoute);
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
        const resultsRevisions = [];
        const resultsRevisionStates = new Set();
        const visualMessages = [];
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
          if (key === "host.log") {
            const args = JSON.stringify(call.args);
            if (guestMessages.length < 48 && /fem2d|visual-job|spawn-job|solve/iu.test(args)) guestMessages.push(args.slice(0, 600));
            for (const match of args.matchAll(/fem2d-results#g\d+:[^:]*:ack\d+\/rev\d+/gu)) {
              if (!resultsRevisionStates.has(match[0]) && resultsRevisions.length < 96) {
                resultsRevisionStates.add(match[0]);
                resultsRevisions.push({ state: match[0], log: args.slice(0, 1800) });
              }
            }
            if (/visual-published|commit-ready|job-completed|final visual/iu.test(args) && visualMessages.length < 80) visualMessages.push(args.slice(0, 1200));
          }
          if (detail.test(key) && count <= 4 && samples.length < 48) {
            samples.push({key, args: JSON.stringify(call.args).slice(0, 800), outcome: JSON.stringify(call.outcome).slice(0, 800)});
          }
        }
        return {actor, terms: counts, jobs, guestMessages, resultsRevisions, visualMessages, samples, truncated: trace?.truncated ?? null};
      })).then(found => found.filter(Boolean)),
      new Promise(resolve => setTimeout(() => resolve(null), 8000)),
    ]) : null;
    return {actors, recorder: typeof take, traces};
  }).catch(error => ({unavailable: String(error)}));
} finally {
  if(workerOverride){evidence.workerExpected=workerExpected;evidence.workerObserved=await Promise.all(workerResponses);evidence.workerMatches=evidence.workerObserved.length>0&&evidence.workerObserved.every(hash=>hash===workerExpected)}
  evidence.workerFaults = await saveFrameWorkerFaults(page, generated, stem);
  evidence.verdict = workerOverride&&!evidence.workerMatches ? "worker-bytes-mismatch" : evidence.originalReceiptRefusal ? "receipt-refused" : evidence.workerFaults.length ? "worker-fault" : evidence.consoleErrors.length ? "console-error" : "completed";
  if (evidence.verdict !== "completed") process.exitCode = 1;
  await writeFile(run, JSON.stringify(evidence, null, 2));
  await browser.close();
}
