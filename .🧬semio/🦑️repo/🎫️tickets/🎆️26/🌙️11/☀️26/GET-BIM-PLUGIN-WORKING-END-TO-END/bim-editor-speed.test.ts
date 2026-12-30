import { describe, expect, it } from "bun:test";
import vectors from "./bim-visible-frame-vectors.json";
import openings from "./bim-opening-deadline-vectors.json";
import { gpuArguments, guestMemoryBytes, installProbe, messageBytes, parseOptions, readDue, summarize } from "./bim-editor-speed.ts";

describe("bim editor speed", () => {
  it("reads the command line and refuses what it does not know", () => {
    expect(parseOptions(["--url", "http://127.0.0.1:6302/x", "--model", "office", "--out", "/tmp/a.json"])).toMatchObject({ url: "http://127.0.0.1:6302", model: "office", samples: 8, memory: true, bytes: true, gpu: true });
    for (const argv of [["--out", "a"], ["--url", "http://h", "--out", "a", "--model", "demo"], ["--url", "http://h", "--out", "a", "--fast", "1"], ["--url", "http://h", "--out", "a", "--samples", "0"], ["--url"]]) expect(() => parseOptions(argv)).toThrow();
  });
  it("draws on the platform's GPU unless told otherwise, and names no software renderer then", () => {
    const repository = ["--headless=new", "--use-angle=swiftshader", "--use-gl=swiftshader", "--enable-unsafe-swiftshader", "--mute-audio"];
    expect(gpuArguments(repository, "darwin", true)).toEqual(["--headless=new", "--mute-audio", "--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"]);
    expect(gpuArguments(repository, "win32", true)).toContain("--use-angle=d3d11");
    expect(gpuArguments(repository, "linux", true)).toContain("--use-angle=vulkan");
    expect(gpuArguments(repository, "darwin", false)).toEqual(repository);
  });
  it("reads a canvas back only where the answer may already be on it", () => {
    expect(readDue(1, false, false, false), "one watched window is read every frame: a host-drawn hover leaves no mark").toBe(true);
    expect(readDue(2, false, false, false), "nothing arrived yet").toBe(false);
    expect(readDue(2, false, true, false), "a patch was installed").toBe(true);
    expect(readDue(2, true, true, false), "3D still waits for its geometry").toBe(false);
    expect(readDue(2, true, false, true), "the geometry revision moved").toBe(true);
  });
  it("summarizes by median, nearest rank p95 and maximum", () => {
    const hundred = Array.from({ length: 100 }, (_, index) => 100 - index);
    expect(summarize(hundred, 100)).toEqual({ count: 100, medianMs: 50.5, p95Ms: 95, maxMs: 100, targetMs: 100, met: true });
    expect(summarize([12, 40, 14], 16)).toMatchObject({ medianMs: 14, p95Ms: 40, met: false });
    expect(summarize([], 16)).toMatchObject({ count: 0, p95Ms: null, met: null });
  });
  it("reads both guest memory lines", () => {
    expect(guestMemoryBytes("[actor] [TRACE] guest linear memory turn=3 bytes=1048576 delta=0 percent=0")).toBe(1048576);
    expect(guestMemoryBytes("guest linear memory at 322961408 B — 60% of the 536870912 B budget")).toBe(322961408);
    expect(guestMemoryBytes("memory pressure")).toBeNull();
  });
  it("counts the payload of a worker message", () => {
    expect(messageBytes({ kind: "turn", payload: [1, 2, 3], blob: new Uint8Array(10), nested: [{ text: "ab" }] })).toBe(4 + 3 + 10 + 2);
  });
  for (const vector of vectors) it(`measures visible pixels: ${vector.name}`, async () => {
    let frame = 0;
    let release: ((event: { timeStamp: number }) => void) | undefined;
    const canvas = { width: 1, height: 1 };
    const surface = { querySelectorAll: () => [canvas], getAttribute: () => frame ? "2" : "1" };
    const context = { clearRect() {}, drawImage() {}, getImageData: () => ({ data: new Uint8Array([vector.pixelFrame !== null && frame >= vector.pixelFrame ? 1 : 0, 0, 0, 255]) }) };
    const stubs = {
      PerformanceObserver: class { observe() {} }, HTMLCanvasElement: class { getContext() {} },
      document: { createElement: () => ({ getContext: () => context }), querySelector: () => surface },
      globalThis: { Worker: class {} } as Record<string, any>,
      addEventListener: (_: string, callback: typeof release) => { release = callback; },
      requestAnimationFrame: (callback: () => void) => { frame++; queueMicrotask(callback); },
      MessageChannel: class { port1 = { onmessage: () => {} }; port2 = { postMessage: () => queueMicrotask(() => this.port1.onmessage()) }; },
      performance: { now: () => frame * 10 }, setTimeout: (callback: () => void) => queueMicrotask(callback),
    };
    new Function(...Object.keys(stubs), `(${installProbe})(${messageBytes}, false, ${readDue})`)(...Object.values(stubs));
    const probe = stubs.globalThis.__bimSpeed;
    probe.arm("pointerup", ["sheet"], 40, false);
    release!({ timeStamp: 0 });
    const result = await probe.pending;
    expect(result.rows[0].changeMs).toBe(vector.expectedMs);
  });
  for (const opening of openings) it(`bounds opening readiness: ${opening.name}`, async () => {
    let now = opening.start;
    const canvas = { width: 1, height: 1 };
    const surface = { querySelectorAll: () => [canvas], querySelector: () => opening.readyFrame !== null && now >= opening.start + opening.readyFrame * 10 ? null : {}, getAttribute: () => "" };
    const context = { clearRect() {}, drawImage() {}, getImageData: () => ({ data: new Uint8Array([0, 0, 0, 255, 1, 0, 0, 255]) }) };
    const stubs = {
      PerformanceObserver: class { observe() {} }, HTMLCanvasElement: class { getContext() {} },
      document: { createElement: () => ({ getContext: () => context }), querySelector: () => surface },
      globalThis: { Worker: class {} } as Record<string, any>,
      requestAnimationFrame: (callback: () => void) => { now += 10; queueMicrotask(callback); },
      MessageChannel: class { port1 = { onmessage: () => {} }; port2 = { postMessage: () => queueMicrotask(() => this.port1.onmessage()) }; },
      performance: { now: () => now },
    };
    new Function(...Object.keys(stubs), `(${installProbe})(${messageBytes}, false, ${readDue})`)(...Object.values(stubs));
    expect(await stubs.globalThis.__bimSpeed.firstComplete("plan", false, opening.timeout)).toBe(opening.expected);
  });
  it("ships a self-contained probe into the page", () => {
    const listened: string[] = [];
    const stubs = { PerformanceObserver: class { observe() { listened.push("measure"); } }, HTMLCanvasElement: class { getContext() {} }, document: { createElement: () => ({}) }, globalThis: { Worker: class {} } as Record<string, unknown> };
    new Function(...Object.keys(stubs), `(${installProbe})(${messageBytes}, true, ${readDue})`)(...Object.values(stubs));
    expect(listened).toEqual(["measure"]);
    expect(Object.keys(stubs.globalThis.__bimSpeed as object)).toEqual(expect.arrayContaining(["read", "firstComplete", "arm", "watchDom", "frames"]));
  });
});
