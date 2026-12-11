import { describe, expect, test } from "bun:test";
import { applyLoadDocumentEffect } from "./🟦️.ts";

const origin = { receiver: 7, operation: 9n, generation: 2n, sequence: 3, attempt: 1 };
function setup(load: (signal: AbortSignal) => Promise<"ready" | "superseded">) {
  const abort = new AbortController(), finished: boolean[] = [];
  let current = true;
  const handle = { pluginId: "p", loadAppDocumentArchive() {}, hostDocumentCancellationSignal: () => abort.signal };
  const baseSession = { pluginId: "p", instanceId: 7, app: { id: "a", label: "A" } };
  const core = {
    documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: new AbortController().signal, progress() {}, finish() {} }), notifyDocumentTransfer() {} } },
    operationDocumentLoads: { begin: () => ({ signal: new AbortController().signal, finish: (value: boolean) => finished.push(value) }) },
    documentLoadGateRef: { current: { markCancelling() {}, cancelling: () => false } },
    focusedExampleProgramRef: { current: null }, exampleBeforePickByProgramRef: { current: new Map() }, committedExamplesByProgramRef: { current: new Map() }, dispatch() {},
  };
  const run = () => applyLoadDocumentEffect({ loadedPlugins: [{ handle }], uiTerminologyRef: { current: "native" }, uiLocaleRef: { current: "en" }, historyStore: { update() {} }, loadDocumentPair: async (_handle: unknown, _id: unknown, _pack: unknown, _spr: unknown, _current: unknown, options: { signal: AbortSignal }) => load(options.signal), isCurrentEffectOwner: () => current, refreshHistorySnapshot: async () => {}, baseSession, effect: { loadDocument: { pack: [1], spr: [2] }, operationOrigin: origin }, core, effectOwner: {}, operation: { instanceId: 7, operation: 9n, generation: 2n } } as never);
  return { run, abort, finished, retire: () => { current = false; } };
}

describe("document load authoritative outcomes", () => {
  test("reports ready only after a committed load", async () => {
    const fixture = setup(async () => "ready");
    expect(await fixture.run()).toBe("ready");
    expect(fixture.finished[0]).toBe(true);
  });
  test("reports cancellation after the loader observes the exact abort", async () => {
    const fixture = setup(async signal => { signal.throwIfAborted(); return "ready"; });
    fixture.abort.abort();
    expect(await fixture.run()).toBe("cancelled");
    expect(fixture.finished[0]).toBe(false);
  });
  test("reports superseded when ownership changes before commit", async () => {
    let retire = () => {};
    const fixture = setup(async () => { retire(); return "ready"; });
    retire = fixture.retire;
    expect(await fixture.run()).toBe("superseded");
    expect(fixture.finished[0]).toBe(false);
  });
  test("does not confuse a fault racing an abort with confirmed cancellation", async () => {
    let abort = () => {};
    const fixture = setup(async () => { abort(); throw new Error("actual load fault"); });
    abort = () => fixture.abort.abort();
    expect(await fixture.run()).toBe("fault");
  });
  test("reports an actual refusal as fault", async () => {
    const fixture = setup(async () => { throw new Error("load refused"); });
    expect(await fixture.run()).toBe("fault");
  });
});
