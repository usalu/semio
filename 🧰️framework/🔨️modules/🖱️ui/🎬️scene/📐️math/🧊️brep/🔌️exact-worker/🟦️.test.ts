import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "./🧬️schema/🔣️.json";
import fixture from "./🧪️tests/🔣️.json";
import { createExactSolidWorkerPort, validateExactCutRequest, type ExactCutWorkerRequest, type ExactCutWorkerResult, type ExactWorkerEndpoint } from "./🟦️";
import { serveExactSolidWorker, type ExactSolidSession } from "../../../../../../../✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/👷️exact-worker/🟦️";

const request = (): ExactCutWorkerRequest => ({ stock: Uint8Array.from(fixture.stock), cutters: fixture.cutters.map(cutter => ({ bytes: Uint8Array.from(cutter.bytes), relativeTransform: Float64Array.from(cutter.relativeTransform) })), tolerance: fixture.tolerance });
const preview = (): ExactCutWorkerResult => ({ positions: new Float32Array([0,0,0,1,0,0,0,1,0]), normals: new Float32Array([0,0,1,0,0,1,0,0,1]), indices: new Uint32Array([0,1,2]), faceIds: new Uint32Array([7]), triangleRoles: new Uint8Array([1]), edgePositions: new Float32Array([0,0,0,1,0,0]), edgeIds: new Uint32Array([9]), edgeSeams: new Uint8Array([1]), vertexIds: new Uint32Array([0,1,2]) });

test("worker schema agrees with independently validated bounded input", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  expect(() => validateExactCutRequest(request())).not.toThrow();
  expect(() => validateExactCutRequest({ ...request(), tolerance: 0 })).toThrow();
  expect(new Ajv().validate(schema, { ...fixture, tolerance: 0 })).toBe(false);
});

test("worker transfers copies and retires the single native session", async () => {
  const channel = new MessageChannel(); const calls: string[] = [];
  const session: ExactSolidSession = {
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
  expect(Array.from(result.indices)).toEqual([0,1,2]); expect(Array.from(result.edgeSeams)).toEqual([1]);
  expect(calls).toEqual(["import:0","import:1","place:cutter:3","cut:stock:placed","preview:result:0.01","close"]);
  expect(progress).toContain("retire"); expect(samples).toBe(12); await worker.close();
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

test("abort drains native cleanup before rejecting and closing the worker", async () => {
  const channel = new MessageChannel(); const calls: string[] = [];
  const session: ExactSolidSession = {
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
