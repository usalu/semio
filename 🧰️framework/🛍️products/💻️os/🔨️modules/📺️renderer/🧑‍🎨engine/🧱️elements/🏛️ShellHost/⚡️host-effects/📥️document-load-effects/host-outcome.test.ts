import { describe, expect, test } from "bun:test";
import { applyLoadDocumentEffect } from "./🟦️.ts";
import { SelectedFileRegistryV1 } from "../🎟️selected-file-operations/🟦️.ts";

const origin = { receiver: 7, operation: 9n, generation: 2n, sequence: 3, attempt: 1 };
function setup(load: (signal: AbortSignal, current: () => boolean) => Promise<boolean>) {
  const abort = new AbortController();
  const finished: boolean[] = [];
  const notices: string[] = [];
  const retries: (() => void)[] = [];
  const refreshed: string[] = [];
  const selectedFileOperations = new SelectedFileRegistryV1();
  let current = true;
  const handle = { pluginId: "p", loadAppDocumentArchive() {}, hostDocumentCancellationSignal: () => abort.signal };
  const baseSession = { pluginId: "p", instanceId: 7, app: { id: "a", label: "A" } };
  const core = {
    documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: new AbortController().signal, progress() {}, finish() {} }), notifyDocumentTransfer(notice: string, _file: string, _kind: string, detail?: { retry?: () => void }) { notices.push(notice); if (detail?.retry) retries.push(detail.retry); } } },
    operationDocumentLoads: { begin: () => ({ signal: abort.signal, progress() {}, markCancelling() {}, finish: (value: boolean) => { if (finished.length === 0) finished.push(value); } }) },
    openDocumentSessionsRef: { current: new Map() },
    documentLoadGateRef: { current: { markCancelling() {}, cancelling: () => false } },
    focusedExampleProgramRef: { current: null }, exampleBeforePickByProgramRef: { current: new Map() }, committedExamplesByProgramRef: { current: new Map() }, dispatch() {}, refreshUi: async (_session: unknown, scope: { kind: string }) => { refreshed.push(scope.kind); },
  };
  const run = () => applyLoadDocumentEffect({ loadedPlugins: [{ handle }], uiTerminologyRef: { current: "native" }, uiLocaleRef: { current: "en" }, historyStore: { update() {} }, loadDocumentPair: async (_handle: unknown, _id: unknown, _pack: unknown, _spr: unknown, ownerCurrent: () => boolean, options: { signal: AbortSignal }) => load(options.signal, ownerCurrent), isCurrentEffectOwner: () => current, refreshHistorySnapshot: async () => {}, baseSession, effect: { loadDocument: { pack: [1], spr: [2] }, operationOrigin: origin }, core, effectOwner: { plugin: handle, session: baseSession }, selectedFileOperations, operation: { instanceId: 7, operation: 9n, generation: 2n } } as never);
  return { run, abort, finished, notices, retries, refreshed, retire: () => { current = false; } };
}

describe("document load authoritative outcomes", () => {
  test("reports ready only after a committed load", async () => {
    const fixture = setup(async () => true);
    expect(await fixture.run()).toBe(true);
    expect(fixture.finished[0]).toBe(true);
  });
  test("reports cancellation after the loader observes the exact abort", async () => {
    const fixture = setup(async signal => { signal.throwIfAborted(); return true; });
    fixture.abort.abort();
    expect(await fixture.run()).toBe(false);
    expect(fixture.notices).toEqual(["load-cancelled"]);
    expect(fixture.finished[0]).toBe(false);
  });
  test("reports superseded when ownership changes before commit", async () => {
    let retire = () => {};
    const fixture = setup(async (_, current) => { retire(); return current(); });
    retire = fixture.retire;
    expect(await fixture.run()).toBe(false);
    expect(fixture.notices).toEqual([]);
    expect(fixture.finished[0]).toBe(false);
  });
  test("does not confuse a fault racing an abort with confirmed cancellation", async () => {
    let abort = () => {};
    const fixture = setup(async () => { abort(); throw new Error("actual load fault"); });
    abort = () => fixture.abort.abort();
    expect(await fixture.run()).toBe(false);
    expect(fixture.notices).toEqual(["load-failed"]);
  });
  test("loads the same document again when the person tries again", async () => {
    let attempts = 0;
    const fixture = setup(async () => { attempts += 1; if (attempts === 1) throw new Error("load refused"); return true; });
    expect(await fixture.run()).toBe(false);
    expect(fixture.retries.length).toBe(1);
    fixture.retries[0]!();
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(attempts).toBe(2);
    expect(fixture.refreshed).toEqual(["full"]);
    expect(fixture.notices).toEqual(["load-failed"]);
  });
  test("reports an actual refusal as fault", async () => {
    const fixture = setup(async () => { throw new Error("load refused"); });
    expect(await fixture.run()).toBe(false);
    expect(fixture.notices).toEqual(["load-failed"]);
  });
});
