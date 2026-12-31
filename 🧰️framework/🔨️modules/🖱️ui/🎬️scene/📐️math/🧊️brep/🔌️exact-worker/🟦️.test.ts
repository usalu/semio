import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "./🧬️schema/🔣️.json";
import fixture from "./🧪️tests/🔣️.json";
import identity from "./🧪️tests/preview-identity.json";
import ordered from "./🧪️tests/ordered-sources.json";
import liveness from "./🧪️tests/worker-liveness.json";
import { createExactSolidWorkerPort, validateExactCutRequest, validateExactPreviewIdentity, type ExactCutWorkerRequest, type ExactCutWorkerResult, type ExactWorkerEndpoint, type ExactWorkerReply } from "./🟦️";
import { serveExactSolidWorker, type ExactSolidSession } from "../../../../../../../✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/👷️exact-worker/🟦️";

const request = (): ExactCutWorkerRequest => ({ stock: Uint8Array.from(fixture.stock), cutters: fixture.cutters.map(cutter => ({ bytes: Uint8Array.from(cutter.bytes), relativeTransform: Float64Array.from(cutter.relativeTransform) })), tolerance: fixture.tolerance });
const preview = (): ExactCutWorkerResult => ({ positions: new Float32Array([0,0,0,1,0,0,0,1,0]), normals: new Float32Array([0,0,1,0,0,1,0,0,1]), indices: new Uint32Array([0,1,2]), faceIds: new Uint32Array([7]), triangleSources: new Uint8Array([1]), edgePositions: new Float32Array([0,0,0,1,0,0]), edgeIds: new Uint32Array([9]), edgeSeams: new Uint8Array([0]), edgeSources: Uint8Array.from(identity.edgeSources), edgeFeatures: Uint8Array.from(identity.edgeFeatures), vertexIds: new Uint32Array([0,1,2]), certificate: { ...identity.certificate, family: "orthogonal" }, labels: identity.labels });

test("worker schema agrees with independently validated bounded input", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  expect(() => validateExactCutRequest(request())).not.toThrow();
  expect(() => validateExactCutRequest({ ...request(), tolerance: 0 })).toThrow();
  expect(new Ajv().validate(schema, { ...fixture, tolerance: 0 })).toBe(false);
});

test("worker transfers copies and retires the single native session", async () => {
  const channel = new MessageChannel(); const calls: string[] = [];
  const session: ExactSolidSession = {
    async ready() {},
    async importExactGlb(bytes) { calls.push(`import:${bytes[0]}`); return bytes[0] ? "cutter" : "stock"; },
    async exactPlacement(source, matrix) { calls.push(`place:${source}:${matrix[3]}`); return "placed"; },
    async exactDifference(stock, cutter) { calls.push(`cut:${stock}:${cutter}`); return "result"; },
    async previewExact(handle, tolerance, options) { calls.push(`preview:${handle}:${tolerance}`); options.onProgress({ phase: "working", turns: 2, completed: 4, total: 8 }); return preview(); },
    async close() { calls.push("close"); },
  };
  serveExactSolidWorker(channel.port2, () => session);
  const worker = createExactSolidWorkerPort(() => channel.port1); const input = request(); const progress: string[] = []; let samples = 0;
  const result = await worker.render(input, { onProgress: event => { progress.push(event.stage); if (event.stage === "preview") samples = (event.completed ?? 0) + (event.total ?? 0); } });
  expect(input.stock.byteLength).toBe(28); expect(input.cutters[0].bytes.byteLength).toBe(28); expect(input.cutters[0].relativeTransform[3]).toBe(3);
  expect(Array.from(result.indices)).toEqual([0,1,2]); expect(Array.from(result.edgeSeams)).toEqual([0]);
  expect({ ...result.certificate, family: String(result.certificate.family) }).toEqual(identity.certificate);
  expect(result.labels).toEqual(identity.labels);
  expect([...result.edgeSources!]).toEqual(identity.edgeSources);
  expect([...result.edgeFeatures!]).toEqual(identity.edgeFeatures);
  const validate = new Ajv().addSchema(schema, "exact-preview").getSchema("exact-preview#/$defs/result")!;
  const json = Object.fromEntries(Object.entries(result).map(([field, value]) => [field, ArrayBuffer.isView(value) ? Array.from(value as Uint8Array) : value]));
  expect(validate(json)).toBe(true);
  expect(validate({ ...json, certificate: { family: "mesh", solidLabel: "1" } })).toBe(false);
  expect(validate({ ...json, edgeFeatures: undefined })).toBe(false);
  expect(validate({ ...json, certificate: { family: "bore", solidLabel: "1", cutterCount: 1 } })).toBe(false);
  expect(calls).toEqual(["import:0","import:1","place:cutter:3","cut:stock:placed","preview:result:0.01","close"]);
  expect(progress).toContain("retire"); expect(samples).toBe(12); await worker.close();
});

test("worker owns bounded copies of aliased input views", async () => {
  class ViewBytes extends Uint8Array {
    override slice(start?: number, end?: number): ViewBytes { return this.subarray(start, end); }
  }
  const bytes = new ViewBytes(fixture.stock.length + fixture.cutters[0].bytes.length + 2).fill(255);
  const stock = bytes.subarray(1, 1 + fixture.stock.length);
  const cutter = bytes.subarray(1 + fixture.stock.length, -1);
  stock.set(fixture.stock); cutter.set(fixture.cutters[0].bytes);
  const expected = [...bytes];
  const imported: number[][] = [], backingSizes: number[] = [];
  const { port1, port2 } = new MessageChannel();
  serveExactSolidWorker(port2, () => ({
    async ready() {},
    async importExactGlb(input) { imported.push([...input]); backingSizes.push(input.buffer.byteLength); return "source"; },
    async exactPlacement() { return "placed"; }, async exactDifference() { return "result"; },
    async previewExact() { return preview(); }, async close() {},
  }));
  const worker = createExactSolidWorkerPort(() => port1);
  try {
    const input = request();
    await worker.render({ ...input, stock, cutters: [{ ...input.cutters[0], bytes: cutter }] });
    expect(imported).toEqual([fixture.stock, fixture.cutters[0].bytes]);
    expect(backingSizes).toEqual([stock.byteLength, cutter.byteLength]);
    expect([...bytes]).toEqual(expected);
  } finally { await worker.close(); }
});

test("the worker rejects missing ordinals and invalid certificates after native retirement", async () => {
  const { port1, port2 } = new MessageChannel();
  const valid = preview();
  const results: ExactCutWorkerResult[] = [
    { ...valid, labels: { ...valid.labels, faces: [{ id: 8, label: "101" }] } },
    { ...valid, certificate: { ...valid.certificate, solidLabel: "18446744073709551616" } },
    { ...valid, edgeSeams: new Uint8Array([1]) },
    valid,
  ];
  let closed = 0;
  serveExactSolidWorker(port2, () => ({
    async ready() {},
    async importExactGlb() { return "source"; },
    async exactPlacement() { return "placed"; },
    async exactDifference() { return "result"; },
    async previewExact() { return results.shift()!; },
    async close() { closed++; },
  }));
  const worker = createExactSolidWorkerPort(() => port1);
  try {
    await expect(worker.render(request())).rejects.toThrow("geometry.exact-preview-labels");
    await expect(worker.render(request())).rejects.toThrow("geometry.exact-preview-certificate");
    await expect(worker.render(request())).rejects.toThrow("geometry.exact-preview-certificate");
    expect(closed).toBe(3);
    const { certificate } = await worker.render(request());
    expect({ ...certificate, family: String(certificate.family) }).toEqual(identity.certificate);
  } finally { await worker.close(); }
});

test("worker transport errors reject the active render and make close immediate", async () => {
  class Endpoint extends EventTarget { terminated = false; postMessage() {} terminate() { this.terminated = true; } }
  const endpoint = new Endpoint();
  const worker = createExactSolidWorkerPort(() => endpoint as unknown as ExactWorkerEndpoint);
  const running = worker.render(request());
  endpoint.dispatchEvent(new Event("messageerror"));
  await expect(running).rejects.toThrow("geometry.exact-worker-transport");
  expect(worker.closed).toBe(true); await worker.close(); expect(endpoint.terminated).toBe(true);
});

test("native refusal retires its session and leaves the worker reusable", async () => {
  const channel = new MessageChannel(); let created = 0, retired = 0;
  serveExactSolidWorker(channel.port2, () => {
    const number = ++created;
    return {
      async ready() {},
      async importExactGlb() { if (number === 1) throw new Error("unsupported exact geometry"); return "source"; },
      async exactPlacement() { return "placed"; }, async exactDifference() { return "result"; },
      async previewExact() { return preview(); }, async close() { retired++; },
    };
  });
  const worker = createExactSolidWorkerPort(() => channel.port1);
  await expect(worker.render(request())).rejects.toThrow("unsupported exact geometry");
  expect(worker.closed).toBe(false); expect(retired).toBe(1);
  expect(Array.from((await worker.render(request())).indices)).toEqual([0,1,2]);
  expect(retired).toBe(2); await worker.close();
});

test("retirement releases the native session even if its progress cannot be sent", async () => {
  const { port1, port2 } = new MessageChannel();
  const endpoint: ExactWorkerEndpoint = port2;
  const post = endpoint.postMessage.bind(endpoint);
  let interrupted = false;
  endpoint.postMessage = (message, transfer) => {
    const reply = message as ExactWorkerReply;
    if (!interrupted && reply.kind === "progress" && reply.progress.stage === "retire") {
      interrupted = true;
      throw new Error("progress delivery failed");
    }
    post(message, transfer);
  };
  let retired = 0;
  serveExactSolidWorker(port2, () => ({
    async ready() {},
    async importExactGlb() { return "source"; },
    async exactPlacement() { return "placed"; },
    async exactDifference() { return "result"; },
    async previewExact() { return preview(); },
    async close() { retired++; },
  }));
  const worker = createExactSolidWorkerPort(() => port1);
  try {
    await expect(worker.render(request())).rejects.toThrow("progress delivery failed");
    expect(retired).toBe(1);
    await worker.render(request());
    expect(retired).toBe(2);
  } finally { await worker.close(); }
});

test("a failed native retirement with no error payload rejects the preview", async () => {
  const { port1, port2 } = new MessageChannel();
  serveExactSolidWorker(port2, () => ({
    async ready() {},
    async importExactGlb() { return "source"; },
    async exactPlacement() { return "placed"; },
    async exactDifference() { return "result"; },
    async previewExact() { return preview(); },
    close() { return Promise.reject(); },
  }));
  const worker = createExactSolidWorkerPort(() => port1);
  try {
    await expect(worker.render(request())).rejects.toThrow("geometry.exact-worker-retirement");
  } finally { await worker.close(); }
});

test("abort drains native cleanup before rejecting and closing the worker", async () => {
  const channel = new MessageChannel(); const calls: string[] = [];
  const session: ExactSolidSession = {
    async ready() {},
    async importExactGlb() { return "source"; },
    async exactPlacement(_, __, options) { calls.push("placement"); return await new Promise((_, reject) => options.signal.addEventListener("abort", () => reject(new Error("cancelled")), { once: true })); },
    async exactDifference() { throw new Error("unexpected difference"); },
    async previewExact() { throw new Error("unexpected preview"); },
    async close() { calls.push("close"); },
  };
  serveExactSolidWorker(channel.port2, () => session);
  const worker = createExactSolidWorkerPort(() => channel.port1); const stop = new AbortController();
  const running = worker.render(request(), { signal: stop.signal, onProgress: progress => { if (progress.stage === "import" && progress.cutter === 0) queueMicrotask(() => stop.abort()); } });
  await expect(running).rejects.toThrow(); expect(calls.at(-1)).toBe("close"); await worker.close();
});


test("queued renders wait for retirement and cancelled queued work never starts", async () => {
  const channel = new MessageChannel(); let created = 0, release: (() => void) | undefined, waiting = false;
  serveExactSolidWorker(channel.port2, () => {
    const number = ++created;
    return {
      async ready() {},
      async importExactGlb() { if (number === 1 && !waiting) { waiting = true; await new Promise<void>(resolve => { release = resolve; }); } return "source"; },
      async exactPlacement() { return "placed"; }, async exactDifference() { return "result"; },
      async previewExact() { return preview(); }, async close() {},
    };
  });
  const worker = createExactSolidWorkerPort(() => channel.port1); const stop = new AbortController();
  const first = worker.render(request()); const cancelled = worker.render(request(), { signal: stop.signal });
  const second = worker.render(request()); stop.abort();
  await expect(cancelled).rejects.toThrow("geometry.exact-solid-cancelled");
  while (!release) await new Promise(resolve => setTimeout(resolve, 0));
  release(); await first; await second; expect(created).toBe(2); await worker.close();
});

test("unresponsive worker is terminated after cancellation or close", async () => {
  class Endpoint extends EventTarget { terminated = false; postMessage() {} terminate() { this.terminated = true; } }
  const endpoint = new Endpoint(), stop = new AbortController();
  const worker = createExactSolidWorkerPort(() => endpoint as unknown as ExactWorkerEndpoint, { shutdownTimeoutMs: 10 });
  const running = worker.render(request(), { signal: stop.signal }); stop.abort();
  await expect(running).rejects.toThrow("geometry.exact-solid-cancelled");
  expect(endpoint.terminated).toBe(true); expect(worker.closed).toBe(true);
  const silent = new Endpoint();
  const other = createExactSolidWorkerPort(() => silent as unknown as ExactWorkerEndpoint, { shutdownTimeoutMs: 10 });
  await other.close(); expect(silent.terminated).toBe(true);
});


test("a queued render starts after the cancelled session retires", async () => {
  const channel = new MessageChannel(); let created = 0, release: (() => void) | undefined; const order: string[] = [];
  serveExactSolidWorker(channel.port2, () => {
    const number = ++created;
    return {
      async ready() {},
      async importExactGlb() { if (number === 1 && !release) await new Promise<void>(resolve => { release = resolve; }); return "source"; },
      async exactPlacement() { return "placed"; }, async exactDifference() { return "result"; },
      async previewExact() { return preview(); }, async close() { order.push("close:" + number); },
    };
  });
  const worker = createExactSolidWorkerPort(() => channel.port1); const stop = new AbortController();
  const first = worker.render(request(), { signal: stop.signal }); const second = worker.render(request());
  while (!release) await new Promise(resolve => setTimeout(resolve, 0));
  stop.abort(); release(); await expect(first).rejects.toThrow("geometry.exact-solid-cancelled");
  await second; expect(order).toEqual(["close:1", "close:2"]); await worker.close();
});


test("startup timeout stops stalled initialization and allows a longer import", async () => {
  const stalled = new MessageChannel(); let terminated = false;
  serveExactSolidWorker(stalled.port2, () => ({
    async ready() { await new Promise<void>(() => {}); }, async importExactGlb() { throw new Error("unexpected import"); },
    async exactPlacement() { throw new Error("unexpected placement"); }, async exactDifference() { throw new Error("unexpected difference"); },
    async previewExact() { throw new Error("unexpected preview"); }, async close() {},
  }));
  const endpoint = stalled.port1 as unknown as ExactWorkerEndpoint;
  endpoint.terminate = () => { terminated = true; stalled.port1.close(); stalled.port2.close(); };
  const worker = createExactSolidWorkerPort(() => endpoint, { startupTimeoutMs: 15 });
  await expect(worker.render(request())).rejects.toThrow("geometry.exact-worker-startup-timeout");
  expect(terminated).toBe(true); expect(worker.closed).toBe(true);
  const channel = new MessageChannel(); const stages: string[] = [];
  serveExactSolidWorker(channel.port2, () => ({
    async ready() {}, async importExactGlb() { await new Promise(resolve => setTimeout(resolve, 150)); return "source"; },
    async exactPlacement() { return "placed"; }, async exactDifference() { return "result"; },
    async previewExact() { return preview(); }, async close() {},
  }));
  const ready = createExactSolidWorkerPort(() => channel.port1, { startupTimeoutMs: 100 });
  await ready.render(request(), { onProgress: progress => stages.push(progress.stage) });
  expect(stages[0]).toBe("initialize"); expect(stages[1]).toBe("import"); await ready.close();
});


test("initialization refusal retires the endpoint and a fresh worker can recover", async () => {
  const failed = new MessageChannel(); let terminated = false;
  serveExactSolidWorker(failed.port2, () => ({
    async ready() { throw new Error("transient wasm initialization"); }, async importExactGlb() { throw new Error("unexpected import"); },
    async exactPlacement() { throw new Error("unexpected placement"); }, async exactDifference() { throw new Error("unexpected difference"); },
    async previewExact() { throw new Error("unexpected preview"); }, async close() {},
  }));
  const endpoint = failed.port1 as unknown as ExactWorkerEndpoint;
  endpoint.terminate = () => { terminated = true; failed.port1.close(); failed.port2.close(); };
  const worker = createExactSolidWorkerPort(() => endpoint);
  await expect(worker.render(request())).rejects.toThrow("transient wasm initialization");
  expect(worker.closed).toBe(true); expect(terminated).toBe(true);
  const channel = new MessageChannel();
  serveExactSolidWorker(channel.port2, () => ({
    async ready() {}, async importExactGlb() { return "source"; }, async exactPlacement() { return "placed"; },
    async exactDifference() { return "result"; }, async previewExact() { return preview(); }, async close() {},
  }));
  const fresh = createExactSolidWorkerPort(() => channel.port1);
  expect(Array.from((await fresh.render(request())).indices)).toEqual([0,1,2]); await fresh.close();
});

test("cancellation while initializing keeps a ready worker reusable", async () => {
  const channel = new MessageChannel(); let resolve!: () => void, entered!: () => void;
  const initialized = new Promise<void>(done => { resolve = done; }); const started = new Promise<void>(done => { entered = done; });
  serveExactSolidWorker(channel.port2, () => ({
    async ready() { entered(); await initialized; }, async importExactGlb() { return "source"; },
    async exactPlacement() { return "placed"; }, async exactDifference() { return "result"; },
    async previewExact() { return preview(); }, async close() {},
  }));
  const worker = createExactSolidWorkerPort(() => channel.port1), stop = new AbortController();
  const first = worker.render(request(), { signal: stop.signal }); await started; stop.abort(); resolve();
  await expect(first).rejects.toThrow("geometry.exact-solid-cancelled"); expect(worker.closed).toBe(false);
  expect(Array.from((await worker.render(request())).indices)).toEqual([0,1,2]); await worker.close();
});


test("a worker lost after ready rejects its active and queued previews", async () => {
  for (const row of liveness.cases) {
    const { port1, port2 } = new MessageChannel();
    port2.addEventListener("message", event => {
      if (event.data.kind !== "run") return;
      port2.postMessage({ kind: "ready", id: event.data.id });
      for (const reply of row.afterReady) port2.postMessage(reply);
    });
    port2.start();
    const worker = createExactSolidWorkerPort(() => port1, { idleTimeoutMs: liveness.idleTimeoutMs, shutdownTimeoutMs: liveness.idleTimeoutMs });
    const first = worker.render(request()).catch(error => error.message);
    const queued = worker.render(request()).catch(error => error.message);
    let guard: ReturnType<typeof setTimeout> | undefined;
    try {
      const timed = new Promise<string>(resolve => { guard = setTimeout(() => resolve("preview remained pending"), liveness.guardTimeoutMs); });
      expect(await Promise.race([Promise.all([first, queued]), timed])).toEqual([row.error, row.error]);
      expect(worker.closed).toBe(true);
    } finally {
      clearTimeout(guard);
      port2.close();
      await worker.close();
    }
  }
});


test("progress renews worker liveness without limiting the total render time", async () => {
  const { port1, port2 } = new MessageChannel();
  let pulse: ReturnType<typeof setInterval> | undefined;
  port2.addEventListener("message", event => {
    if (event.data.kind === "close") { port2.postMessage({ kind: "closed" }); return; }
    if (event.data.kind !== "run") return;
    const { id } = event.data;
    port2.postMessage({ kind: "ready", id });
    let completed = 0;
    pulse = setInterval(() => {
      port2.postMessage({ kind: "progress", id, progress: { stage: "preview", completed: ++completed, total: 15 } });
      if (completed === 15) {
        clearInterval(pulse);
        port2.postMessage({ kind: "result", id, result: preview() });
      }
    }, 15);
  });
  port2.start();
  const worker = createExactSolidWorkerPort(() => port1, { idleTimeoutMs: 120, shutdownTimeoutMs: 120 });
  try {
    const completions: number[] = [];
    await worker.render(request(), { onProgress: progress => completions.push(progress.completed!) });
    expect(completions).toEqual(Array.from({ length: 15 }, (_, index) => index + 1));
    expect(worker.closed).toBe(false);
  } finally {
    clearInterval(pulse);
    await worker.close();
    port2.close();
  }
});


test("ordered source ordinals stay distinct from face and edge identities", () => {
  const value = {
    ...preview(), certificate: { ...preview().certificate, cutterCount: ordered.cutterCount },
    faceIds: Uint32Array.from(ordered.faces), triangleSources: Uint8Array.from(ordered.triangleSources),
    edgeIds: Uint32Array.from(ordered.edges), edgeSources: Uint8Array.from(ordered.edgeSources),
    edgeFeatures: Uint8Array.from(ordered.edgeFeatures), edgeSeams: new Uint8Array(ordered.edges.length),
    labels: { faces: [4, 8, 2].map(id => ({ id, label: String(100 + id) })), edges: [2, 4, 8].map(id => ({ id, label: String(200 + id) })) },
  };
  expect(() => validateExactPreviewIdentity(value, 2)).not.toThrow();
  expect(() => validateExactPreviewIdentity(value, 1)).toThrow("geometry.exact-preview-certificate");
  const missingSecondFaceSource = new Uint8Array([0, 1, 1, 1]);
  expect(() => validateExactPreviewIdentity({ ...value, triangleSources: missingSecondFaceSource }, 2)).toThrow("geometry.exact-preview-edges");
  expect(() => validateExactPreviewIdentity({ ...value, certificate: { ...value.certificate, family: "bore" } }, 2)).toThrow("geometry.exact-preview-certificate");
  for (const row of ordered.invalid) {
    const field = row.field as "triangleSources" | "edgeSources" | "edgeFeatures";
    const damaged = value[field].slice();
    damaged[row.index] = row.value;
    expect(() => validateExactPreviewIdentity({ ...value, [field]: damaged }, 2)).toThrow();
  }
});


test("worker refuses a certificate for fewer cutters and transfers a valid ordered source", async () => {
  const { port1, port2 } = new MessageChannel();
  const input = request(), first = input.cutters[0]!;
  const second = { ...first, relativeTransform: Float64Array.from(first.relativeTransform) };
  second.relativeTransform[3] = 9;
  const placements: number[] = [];
  let retired = 0;
  serveExactSolidWorker(port2, () => ({
    async ready() {}, async importExactGlb() { return "imported"; },
    async exactPlacement(_, transform) { placements.push(transform[3]!); return "placed"; },
    async exactDifference() { return "cut"; },
    async previewExact() {
      const valid = preview();
      return retired === 0 ? valid : {
        ...valid, certificate: { ...valid.certificate, cutterCount: 2 },
        triangleSources: new Uint8Array([2]), edgeSources: new Uint8Array([2]),
      };
    },
    async close() { retired++; },
  }));
  const worker = createExactSolidWorkerPort(() => port1);
  try {
    const two = { ...input, cutters: [first, second] };
    await expect(worker.render(two)).rejects.toThrow("geometry.exact-preview-certificate");
    const output = await worker.render(two);
    expect([...output.triangleSources]).toEqual([2]);
    expect([...output.edgeSources!]).toEqual([2]);
    expect(placements).toEqual([3, 9, 3, 9]);
    expect(retired).toBe(2);
  } finally { await worker.close(); }
});
