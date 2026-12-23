import { describe, expect, it } from "bun:test";
import { guestMemoryBytes, installProbe, messageBytes, parseOptions, summarize } from "./bim-editor-speed.ts";

describe("bim editor speed", () => {
  it("reads the command line and refuses what it does not know", () => {
    expect(parseOptions(["--url", "http://127.0.0.1:6302/x", "--model", "office", "--out", "/tmp/a.json"])).toMatchObject({ url: "http://127.0.0.1:6302", model: "office", samples: 8, memory: true, bytes: true });
    for (const argv of [["--out", "a"], ["--url", "http://h", "--out", "a", "--model", "demo"], ["--url", "http://h", "--out", "a", "--fast", "1"], ["--url", "http://h", "--out", "a", "--samples", "0"], ["--url"]]) expect(() => parseOptions(argv)).toThrow();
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
  it("ships a self-contained probe into the page", () => {
    const listened: string[] = [];
    const stubs = { PerformanceObserver: class { observe() { listened.push("measure"); } }, HTMLCanvasElement: class { getContext() {} }, document: { createElement: () => ({}) }, globalThis: { Worker: class {} } as Record<string, unknown> };
    new Function(...Object.keys(stubs), `(${installProbe})(${messageBytes}, true)`)(...Object.values(stubs));
    expect(listened).toEqual(["measure"]);
    expect(Object.keys(stubs.globalThis.__bimSpeed as object)).toEqual(expect.arrayContaining(["read", "firstComplete", "arm", "watchDom", "frames"]));
  });
});
