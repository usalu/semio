import { describe, expect, it } from "bun:test";
import { readFileSync } from "node:fs";
import ts from "typescript";
const source = readFileSync(new URL("../🏃️scenario.ts", import.meta.url), "utf8");
const start = source.indexOf("export function notifySignedLayoutHubReadyV1(");
const end = source.indexOf("type SignedLayoutLegacyContinuationV1", start);
if (start < 0 || end < 0) throw Error("actual ready helper required");
const helper = ts.transpileModule(source.slice(start, end).replace("export function", "function"), { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None } }).outputText;
const notifySignedLayoutHubReadyV1 = new Function(`${helper}; return notifySignedLayoutHubReadyV1`)() as (control: ResourceLeaseControl, origin: string, callback: (scope: Readonly<{ control: ResourceLeaseControl; origin: string }>) => undefined) => void;
import type { ResourceLeaseControl } from "@semio-tech/process/leases";

const control = (signal: AbortSignal): ResourceLeaseControl => ({ signal, remainingMilliseconds: () => 1_000, publish: () => {}, yieldContinuation: async () => {} });

describe("signed Layout Hub readiness rendezvous", () => {
  it("publishes the exact origin and control synchronously in a frozen scope", () => {
    const issued = control(new AbortController().signal);
    let observed: unknown;
    notifySignedLayoutHubReadyV1(issued, "http://127.0.0.1:4123", scope => { observed = scope; return undefined; });
    expect(observed).toEqual({ control: issued, origin: "http://127.0.0.1:4123" });
    expect(Object.isFrozen(observed)).toBe(true);
  });
  it("places ready and join within the owned Hub lifecycle", () => {
    expect(source.indexOf("const readiness = await waitForReadiness")).toBeLessThan(source.indexOf("if (options?.onReady) notifySignedLayoutHubReadyV1"));
    expect(source.indexOf("if (options?.onReady) notifySignedLayoutHubReadyV1")).toBeLessThan(source.indexOf("const browserPlan = await openPlan"));
    expect(source.indexOf("Promise.all(sockets.map(socket => socket.closed))")).toBeLessThan(source.indexOf("await continuation?.("));
    expect(source.indexOf("await continuation?.(")).toBeLessThan(source.indexOf("await finishLocalHub(run)"));
  });
  it("creates a distinct verified disposable document before the pointer continuation", () => {
    expect(source).toContain('const creation = await createLayoutDocument("Isolated Layout original")');
    expect(source).toContain('const disposable = (await createLayoutDocument("Isolated Layout drawing witness")).ready!');
    expect(source).toContain("assert.notStrictEqual(disposable.artifactId, documentId)");
    expect(source).toContain("const pointerPlan = await openPlan(browserAuthor.token");
    expect(source.indexOf("await continuation?.(")).toBeLessThan(source.indexOf("await options.onDisposable("));
    expect(source.indexOf("await options.onDisposable(")).toBeLessThan(source.indexOf("await finishLocalHub(run)"));
  });
  it("refuses an aborted control and a callback that returns work", () => {
    const cancelled = new AbortController();
    cancelled.abort(new Error("cancelled"));
    expect(() => notifySignedLayoutHubReadyV1(control(cancelled.signal), "http://127.0.0.1:4123", () => undefined)).toThrow("cancelled");
    expect(() => notifySignedLayoutHubReadyV1(control(new AbortController().signal), "http://127.0.0.1:4123", (() => 1) as never)).toThrow("synchronously");
  });
});
