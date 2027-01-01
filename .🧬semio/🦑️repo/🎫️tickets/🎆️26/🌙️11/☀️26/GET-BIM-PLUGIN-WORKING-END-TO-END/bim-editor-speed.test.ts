import { pagesWindowSurface } from "./site/window-surface.mjs";
import { describe, expect, it } from "bun:test";
import vectors from "./bim-visible-frame-vectors.json";
import fixture from "./bim-speed-fixture.vectors.json";
import lifecycle from "./bim-speed-probe-lifecycle.vectors.json";
import openings from "./bim-opening-deadline-vectors.json";
import { witnessSpeedGestureV1, gpuArguments, guestMemoryBytes, installProbe, measureDragCommitsV1, messageBytes, parseOptions, readDue, runDragCommitsV1, selectSpeedFixtureV1, summarize } from "./bim-editor-speed.ts";
import drag from "./bim-drag-speed-vectors.json";

describe("bim editor speed", () => {
  it("performs eight independent alternating drags and previews only the first", async () => {
    const events: { kind: string; y?: number }[] = [];
    await runDragCommitsV1(drag.start, drag.displacement, {
      select: async y => { events.push({ kind: "select", y }); },
      press: async () => { events.push({ kind: "press" }); },
      preview: async y => { events.push({ kind: "preview", y }); },
      move: async y => { events.push({ kind: "move", y }); },
      release: async () => { events.push({ kind: "release" }); },
      cleanup: async () => { events.push({ kind: "cleanup" }); },
    });
    expect(events.filter(e => e.kind === "select").map(e => e.y)).toEqual(drag.starts);
    expect(events.filter(e => e.kind === "preview").map(e => e.y)).toEqual(drag.preview);
    expect(events.filter(e => e.kind === "move").map(e => e.y)).toEqual(drag.ends.slice(1));
    expect(events.filter(e => e.kind === "release")).toHaveLength(8);
    expect(events.filter(e => e.kind === "press")).toHaveLength(8);
    expect(events.some(e => e.kind === "cleanup")).toBe(false);
    expect(events.at(-1)?.kind).toBe("release");
  });
  it("rejects out-of-bounds paths before input and releases a failed press", async () => {
    const events: string[] = [];
    const ops = { select: async () => { events.push("select"); }, press: async () => { events.push("press"); }, preview: async () => { events.push("preview"); throw Error("interrupted"); }, move: async () => { events.push("move"); }, release: async () => { events.push("release"); }, cleanup: async () => { events.push("cleanup"); } };
    for (const [start, distance] of [[0.98, 0.08], [-0.01, 0.08], [0.2, 0], [Number.NaN, 0.08], [0.2, Number.POSITIVE_INFINITY]]) {
      await expect(runDragCommitsV1(start!, distance!, ops)).rejects.toThrow("bounds");
    }
    expect(events).toEqual([]);
    await expect(runDragCommitsV1(drag.start, drag.displacement, ops)).rejects.toThrow("interrupted");
    expect(events).toEqual(["select", "press", "preview", "cleanup"]);
    events.length = 0;
    await expect(runDragCommitsV1(drag.start, drag.displacement, { ...ops, press: async () => { events.push("press"); throw Error("press failed"); } })).rejects.toThrow("press failed");
    expect(events).toEqual(["select", "press", "cleanup"]);
  });
  it("drives real mouse adapter events and records each measured commit", async () => {
    const events: string[] = [], selected: number[] = [], moved: number[] = [];
    const page = { mouse: {
      click: async (_x: number, y: number) => { events.push("click"); selected.push(y); },
      down: async () => { events.push("down"); },
      move: async (_x: number, y: number) => { events.push("move"); moved.push(y); },
      up: async () => { events.push("up"); },
    }, waitForTimeout: async (ms: number) => { expect(ms).toBe(500); } };
    const observations: string[] = [];
    await measureDragCommitsV1(page, { at: (x, y) => [x, y] }, drag.start, {
      act: async (type, windows, input, waitMs) => {
        observations.push(`${type}|${windows.join(",")}|${waitMs}`);
        await input();
        return type;
      },
      record: (name, sample, revised) => { expect([name, sample, revised]).toEqual(["drag", "pointermove", false]); },
      committed: (name, sample) => { expect([name, sample]).toEqual(["commitDrag", "pointerup"]); },
    });
    expect(selected).toEqual(drag.starts);
    expect(moved).toEqual([...drag.preview, ...drag.ends.slice(1)]);
    expect(events.filter(e => e === "down")).toHaveLength(8);
    expect(events.filter(e => e === "up")).toHaveLength(8);
    expect(observations.filter(e => e === "pointermove|bim-edit-plan|600")).toHaveLength(8);
    expect(observations.filter(e => e === "pointerup|bim-edit-plan,bim-edit-world|30000")).toHaveLength(8);
  });
  it("releases the mouse if measurement fails after pressing", async () => {
    const events: string[] = [];
    const page = { mouse: { click: async () => { events.push("click"); }, down: async () => { events.push("down"); }, move: async () => { events.push("move"); }, up: async () => { events.push("up"); } }, waitForTimeout: async () => {} };
    await expect(measureDragCommitsV1(page, { at: (x, y) => [x, y] }, drag.start, {
      act: async (_type, _windows, input) => { await input(); throw Error("measurement failed"); },
      record: () => {}, committed: () => {},
    })).rejects.toThrow("measurement failed");
    expect(events).toEqual(["click", "down", "move", "up"]);
  });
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
      cancelAnimationFrame() {},
      MessageChannel: class { port1 = { onmessage: () => {}, close() {} }; port2 = { postMessage: () => queueMicrotask(() => this.port1.onmessage()), close() {} }; },
      performance: { now: () => frame * 10 }, setTimeout: (callback: () => void, delay: number) => delay === 300 ? (queueMicrotask(callback), 0) : setTimeout(callback, delay),
    };
    new Function(...Object.keys(stubs), `(${installProbe})(${messageBytes}, false, ${readDue}, ${pagesWindowSurface})`)(...Object.values(stubs));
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
      cancelAnimationFrame() {},
      MessageChannel: class { port1 = { onmessage: () => {}, close() {} }; port2 = { postMessage: () => queueMicrotask(() => this.port1.onmessage()), close() {} }; },
      performance: { now: () => now },
    };
    new Function(...Object.keys(stubs), `(${installProbe})(${messageBytes}, false, ${readDue}, ${pagesWindowSurface})`)(...Object.values(stubs));
    expect(await stubs.globalThis.__bimSpeed.firstComplete("plan", false, opening.timeout)).toBe(opening.expected);
  });
  for (const vector of lifecycle.cases) it(`cleans up browser witnesses: ${vector.name}`, async () => {
    let now = 0, pixel = 0, ports = 0, disconnects = 0, id = 0, displayedSchedule = false;
    const events = new Map<string, (event: { timeStamp: number }) => void>();
    const timers = new Map<number, () => void>();
    const frames = new Map<number, () => void>();
    let mutate: (() => void) | undefined;
    const world = "world" in vector && vector.world;
    const canvas = { width: 1, height: 1, dataset: { worldGeometryVertices: "12", get worldGeometryRevision() { return "current" in vector && vector.current && pixel ? "2" : "1"; } } };
    const surface = {
      getAttribute: (name:string) => world && name === "data-world-geometry-revision" ? (pixel ? "2" : "1") : world && name === "data-meshes-json" ? (pixel && "empty" in vector && vector.empty ? "[]" : "[1]") : null,
      querySelectorAll: (selector:string) => selector === "table thead th" ? [{ textContent: displayedSchedule ? "Quantity" : "Name" }] : [canvas],
      querySelector: (selector:string) => selector === "canvas[data-world-geometry-drawn]" ? (world ? canvas : null) : selector === "progress" || displayedSchedule ? null : {},
    };
    const context = { clearRect() {}, drawImage() {}, getImageData: () => ({ data: new Uint8Array([0, 0, 0, 255, pixel, 0, 0, 255]) }) };
    const stubs = {
      PerformanceObserver: class { observe() {} }, HTMLCanvasElement: class { getContext() {} },
      MutationObserver: class { constructor(callback: () => void) { mutate = callback; } observe() {} disconnect() { disconnects++; } },
      document: { createElement: () => ({ getContext: () => context }), querySelector: () => surface },
      globalThis: {} as Record<string, any>,
      addEventListener: (type: string, callback: (event: { timeStamp: number }) => void) => events.set(type, callback),
      removeEventListener: (type: string) => events.delete(type),
      setTimeout: (callback: () => void, delay: number) => {
        if (delay === 300) { queueMicrotask(callback); return ++id; }
        timers.set(++id, callback);
        return id;
      },
      clearTimeout: (handle: number) => timers.delete(handle),
      requestAnimationFrame: (callback: () => void) => { frames.set(++id, callback); return id; },
      cancelAnimationFrame: (handle: number) => frames.delete(handle),
      MessageChannel: class {
        port1 = { onmessage: () => {}, close: () => { ports++; } };
        port2 = { postMessage: () => this.port1.onmessage(), close: () => { ports++; } };
      },
      performance: { now: () => now },
    };
    new Function(...Object.keys(stubs), `(${installProbe})(${messageBytes}, false, ${readDue}, ${pagesWindowSurface})`)(...Object.values(stubs));
    const probe = stubs.globalThis.__bimSpeed;
    const type = vector.kind === "preview" ? "pointermove" : "pointerup";
    if (vector.kind === "schedule") probe.watchSchedule("sheet", vector.deadline);
    else probe.arm(type, ["sheet"], vector.deadline, world);
    if (vector.event !== null) {
      now = vector.event;
      const receive = events.get(type)!;
      events.delete(type);
      receive({ timeStamp: now });
      await Promise.resolve();
    }
    if (vector.frame !== null) {
      if ("mark" in vector && vector.mark) probe.marks.push({ name: "patch.install", start: now, duration: 1, surfaceId: vector.mark.surface, instanceId: vector.mark.instance });
      if (vector.kind === "schedule") { displayedSchedule = !("result" in vector && vector.result === false); mutate!(); await Promise.resolve(); }
      now = vector.frame;
      pixel = 1;
      for (const render of [...frames.values()]) render();
      await Promise.resolve();
      now += vector.deadline + 1;
      for (const [handle, expire] of [...timers]) { timers.delete(handle); expire(); }
    } else {
      now += vector.deadline + 5000;
      for (const [handle, expire] of [...timers]) { timers.delete(handle); expire(); }
    }
    const result = await probe.pending;
    const row = result?.rows?.[0];
    const observed = vector.kind === "commit" ? row?.revisedMs : row?.changeMs ?? result?.changeMs;
    expect(observed ?? null).toBe(vector.expected);
    expect(ports).toBe(vector.ports);
    expect(disconnects).toBe(vector.disconnects);
    expect([events.size, timers.size, frames.size]).toEqual([0, 0, 0]);
  });
  for (const vector of fixture.cases) it(`witnesses the speed document: ${vector.name}`, async () => {
    let current = vector.start, seq = 2;
    const picked: string[] = [];
    let armed = -1;
    const result = selectSpeedFixtureV1(vector.target, {
      open: async () => {},
      close: async () => {},
      selected: async (id) => current === id,
      sequence: async () => seq,
      arm: async (before) => { armed = before; },
      pick: async (id) => {
        picked.push(id);
        if (!("error" in vector) || vector.error !== "selection") current = id;
        if (!("error" in vector) || vector.error !== "advance") seq++;
      },
      committed: async () => seq,
      frames: async () => [11, 12],
    });
    if ("error" in vector) await expect(result).rejects.toThrow(vector.error);
    else expect(await result).toEqual({ fixture: { id: picked.at(-1), before: vector.before, after: vector.after }, frames: [11, 12] });
    expect(picked).toEqual(vector.pick);
    expect(armed).toBe(vector.before);
  });
  it("measures both opening frames after the same commit and current World draw", async () => {
    let frame = 0, current = "plan";
    const canvas = { width: 1, height: 1, dataset: { get worldGeometryRevision() { return frame >= 3 ? "2" : "1"; }, worldGeometryVertices: "72" } };
    const surface = {
      querySelectorAll: () => [canvas],
      querySelector: (selector:string) => selector === "canvas[data-world-geometry-drawn]" ? canvas : null,
      getAttribute: (name:string) => name === "data-world-geometry-revision" ? "2" : name === "data-meshes-json" ? "[1]" : null,
    };
    const context = {
      clearRect() {}, drawImage() {},
      getImageData: () => ({ data: new Uint8Array([0, 0, 0, 255, frame >= (current === "plan" ? 3 : 1) ? 2 : 1, 0, 0, 255]) }),
    };
    const stubs = {
      PerformanceObserver: class { observe() {} }, HTMLCanvasElement: class { getContext() {} },
      document: {
        createElement: () => ({ getContext: () => context }),
        querySelector: (selector: string) => { current = selector.includes("plan") ? "plan" : "world"; return surface; },
        getElementById: () => ({ getAttribute: () => frame < 2 ? "2" : "3" }),
      },
      globalThis: {} as Record<string, any>,
      requestAnimationFrame: (callback: () => void) => { frame++; queueMicrotask(callback); },
      cancelAnimationFrame() {},
      MessageChannel: class { port1 = { onmessage: () => {}, close() {} }; port2 = { postMessage: () => queueMicrotask(() => this.port1.onmessage()), close() {} }; },
      performance: { now: () => frame * 10 },
    };
    new Function(...Object.keys(stubs), `(${installProbe})(${messageBytes}, false, ${readDue}, ${pagesWindowSurface})`)(...Object.values(stubs));
    expect(await stubs.globalThis.__bimSpeed.firstFrames([["plan", false], ["world", true]], 0, 40, 2)).toEqual([30, 30]);
  });
  it("ships a self-contained probe into the page", () => {
    const listened: string[] = [];
    const stubs = { PerformanceObserver: class { observe() { listened.push("measure"); } }, HTMLCanvasElement: class { getContext() {} }, document: { createElement: () => ({}) }, globalThis: { Worker: class {} } as Record<string, unknown> };
    new Function(...Object.keys(stubs), `(${installProbe})(${messageBytes}, true, ${readDue}, ${pagesWindowSurface})`)(...Object.values(stubs));
    expect(listened).toEqual(["measure"]);
    expect(Object.keys(stubs.globalThis.__bimSpeed as object)).toEqual(expect.arrayContaining(["read", "firstComplete", "arm", "watchSchedule", "frames"]));
  });
});

it("captures navigation before and after the timing window", async () => {
  const events: string[] = []; let value = 1;
  const result = await witnessSpeedGestureV1("canvas", async () => { events.push("read"); return value; }, async () => { events.push("start"); value = 2; events.push("stop"); });
  expect(events).toEqual(["read", "start", "stop", "read"]);
  expect(result).toEqual({kind:"canvas",before:1,after:2});
  await expect(witnessSpeedGestureV1("canvas", async () => 1, async () => {})).rejects.toThrow("did not change");
});

it("samples navigation between rendered boundaries and cancels after the last frame", async () => {
  let now = 0, id = 0;
  const pending = new Map<number, (at: number) => void>();
  const draw = (at: number) => {
    now = at;
    const frame = [...pending];
    pending.clear();
    for (const [, fn] of frame) fn(at);
  };
  const globals = {
    PerformanceObserver: class { observe() {} }, HTMLCanvasElement: class { getContext() {} },
    document: { createElement: () => ({ getContext: () => ({}) }) },
    globalThis: { Worker: class {} } as Record<string, any>,
    requestAnimationFrame: (fn: (at: number) => void) => { pending.set(++id, fn); return id; },
    cancelAnimationFrame: (frame: number) => pending.delete(frame),
    MessageChannel: class { port1 = { onmessage: () => {}, close() {} }; port2 = { postMessage: () => queueMicrotask(() => this.port1.onmessage()), close() {} }; },
    performance: { now: () => now },
  };
  new Function(...Object.keys(globals), `(${installProbe})(${messageBytes}, false, ${readDue}, ${pagesWindowSurface})`)(...Object.values(globals));
  const probe = globals.globalThis.__bimSpeed;
  const start = probe.frames();
  draw(0);
  await start;
  draw(16);
  const end = probe.stopFrames();
  draw(56);
  expect(await end).toEqual([16,40]);
  expect(pending.size).toBe(0);
  draw(72);
  expect(await end).toEqual([16,40]);
});
