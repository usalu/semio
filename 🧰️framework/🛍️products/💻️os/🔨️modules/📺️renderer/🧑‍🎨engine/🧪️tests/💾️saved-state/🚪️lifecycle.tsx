import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import choices from "./close-actions.json" with { type: "json" };
import { createMemoryStoragePort } from "@semio-tech/framework";
import { decodeBackboneWorkerRequest, encodeBackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { useCloseDocumentState } from "../../🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🟠️close-document/🟦️.ts";
import { commitLocalFoldersConfigMutationV1, readLocalFolderBindingsV1 } from "../../🧱️elements/🏛️ShellHost/📎️local-folders/🟦️.tsx";

afterEach(() => { cleanup(); vi.useRealTimers(); });

function setup(persist = vi.fn((_owner: unknown, signal: AbortSignal, proof: { current: () => boolean }) => new Promise<void>((_, reject) => {
  const expire = () => { clearInterval(timer); signal.removeEventListener("abort", expire); reject(Error("archive owner expired")); };
  const timer = setInterval(() => { if (!proof.current()) expire(); }, 25);
  signal.addEventListener("abort", expire, { once: true });
}))) {
  const storage = createMemoryStoragePort();
  const entry = (id: string) => ({ documentId: id, clientInstanceId: id, plugin: {}, rejectReady: vi.fn(), replacements: { invalidate: vi.fn() }, persistenceBindings: [{ kind: "folder" }], session: { pluginId: "stdio", app: { id: "txt" }, instanceId: 1 } });
  const documents = new Map([["a", entry("a")], ["b", entry("b")]]);
  const sealed = new Set<object>();
  const postMessage = vi.fn((_message: {wire: Uint8Array}) => undefined);
  const worker = Object.assign(new EventTarget(), { postMessage });
  const retire = vi.fn(async () => {});
  const shellState = { sync: { syncBackboneUri: "actor://a", syncStatusByDocumentId: { a: { persisted: false, pendingMutations: 1 }, b: { persisted: false, pendingMutations: 1 } } } };
  const options = {
    scope: { storage }, openDocumentSessionsRef: { current: documents }, shellStateRef: { current: shellState },
    resolveSyncTargetSession: () => null, loadedPlugins: [], syncBackboneUri: "actor://a",
    closeDocumentRef: { current: null }, localDocumentOwnerRegistry: { retire: vi.fn() },
    backboneWorkerRef: { current: worker }, socketActorReadyRef: { current: new Map() },
    inferencePortOpeningRef: { current: null }, inferencePortOwnerRef: { current: null },
    liveDialogRef: { current: null }, rebootstrapDiscardedSessionsRef: { current: new Set() },
    spaceDirectoryHistoriesRef: { current: new Map() },
    retireDocumentAttachment: retire, retireBrowserActorUi: vi.fn(), cancelSpaceArtifactCreationsForRuntime: vi.fn(),
    setInferenceHistoryByRuntimeKey: vi.fn(), setPresencePeersByRuntimeKey: vi.fn(), setBootstrapUiByDocument: vi.fn(), setExecutionTargetUiByDocument: vi.fn(),
    core: {
      sessionRef: { current: null }, scope: { i18n: { language: "en" } },
      admitProgramRetirementRef: { current: null }, keptDocumentFolderRef: { current: null },
      tutorialRunRef: { current: null }, documents: { releaseBrowserDocumentBindingV1: vi.fn(async () => {}) },
      sessionWorkRef: { current: { pending: () => 0 } }, persistProgramDocumentRef: { current: persist },
      sealedInstancesRef: { current: { sealed: (handle: object) => sealed.has(handle), seal: (handle: object) => sealed.add(handle), unseal: (handle: object) => sealed.delete(handle) } },
    }, dispatch: vi.fn(),
  } as unknown as Parameters<typeof useCloseDocumentState>[0];
  const hook = renderHook(() => useCloseDocumentState(options));
  return { ...hook, storage, documents, shellState, entry, sealed, persist, worker, postMessage, retire };
}

describe("document close lifecycle", () => {
  it.each(choices.commitRace)("honors the worker's $receipt receipt when cancellation crosses commit (retry $retry)", async ({ receipt, result, attached, retry }) => {
    const view = setup(vi.fn(async () => {})), owner = view.documents.get("a")!;
    let closing!: Promise<"close" | "stay">;
    await act(async () => { closing = view.result.current.requestCloseDocument("a"); });
    if (retry) {
      const first = decodeBackboneWorkerRequest(view.postMessage.mock.calls[0]![0].wire);
      if (first.kind !== "prepareClose") throw Error("missing first preparation");
      const wire = encodeBackboneWorkerResponse({ ...first, kind: "closeReceipt", status: "unsaved" });
      await act(async () => { view.worker.dispatchEvent(new MessageEvent("message", { data: { wire } })); });
      await act(async () => view.result.current.closePrompt!.onRetry());
    }
    const prepare = decodeBackboneWorkerRequest(view.postMessage.mock.calls.at(-1)![0].wire);
    if (prepare.kind !== "prepareClose") throw Error("missing preparation");
    const respond = (status: "ready" | "closed" | "cancelled") => {
      const wire = encodeBackboneWorkerResponse({ ...prepare, kind: "closeReceipt", status });
      view.worker.dispatchEvent(new MessageEvent("message", { data: { wire } }));
    };
    await act(async () => respond("ready"));
    await act(async () => view.result.current.closePrompt!.onKeep());
    expect(view.sealed.has(owner.plugin)).toBe(true);
    await act(async () => { respond(receipt as "closed" | "cancelled"); await closing; });
    expect(await closing).toBe(result);
    expect(view.documents.has("a")).toBe(attached);
    expect(view.sealed.has(owner.plugin)).toBe(false);
  });

  it("keeps the original seal while the same attachment is closing", async () => {
    const view = setup(), owner = view.documents.get("a")!;
    let first!: Promise<"close" | "stay">;
    await act(async () => { first = view.result.current.requestCloseDocument("a"); });
    let second!: Promise<"close" | "stay">;
    await act(async () => { second = view.result.current.requestCloseDocument("a"); });
    expect(view.sealed.has(owner.plugin)).toBe(true);
    await act(async () => { view.result.current.closePrompt!.onKeep(); await Promise.all([first, second]); });
    expect(view.sealed.has(owner.plugin)).toBe(false);
  });

  it("requires exact folder custody even if the cached status is already saved", async () => {
    const view = setup(), entry = view.documents.get("a")!;
    view.shellState.sync.syncStatusByDocumentId.a = { persisted: true, pendingMutations: 0 };
    let closing!: Promise<"close" | "stay">;
    await act(async () => { closing = view.result.current.requestCloseDocument("a"); });
    expect(view.persist).toHaveBeenCalledWith(expect.objectContaining({ handle: entry.plugin }), expect.any(AbortSignal), expect.objectContaining({ runtimeKey: "a", clientInstanceId: "a" }));
    expect(view.sealed.has(entry.plugin)).toBe(true);
    expect(view.documents.get("a")).toBe(entry);
    await act(async () => { view.result.current.closePrompt!.onKeep(); await closing; });
    expect(await closing).toBe("stay");
    expect(view.sealed.has(entry.plugin)).toBe(false);
    expect(view.documents.get("a")).toBe(entry);
  });

  it("keeps the mounted attachment until the exact worker commit replies", async () => {
    const view = setup(vi.fn(async () => {})), owner = view.documents.get("a")!;
    let closing!: Promise<"close" | "stay">;
    await act(async () => { closing = view.result.current.requestCloseDocument("a"); });
    const prepare = decodeBackboneWorkerRequest(view.postMessage.mock.calls[0]![0].wire);
    if (prepare.kind !== "prepareClose") throw Error("Missing explicit folder close preparation");
    const respond = (status: "ready" | "closed") => {
      const {documentId, clientInstanceId, requestId, spaceId} = prepare;
      const wire = encodeBackboneWorkerResponse({kind: "closeReceipt", documentId, clientInstanceId, requestId, ...(spaceId === undefined ? {} : {spaceId}), status});
      view.worker.dispatchEvent(new MessageEvent("message", {data: {wire}}));
    };
    expect(view.documents.get("a")).toBe(owner);
    expect(view.retire).not.toHaveBeenCalled();
    await act(async () => respond("ready"));
    expect(decodeBackboneWorkerRequest(view.postMessage.mock.calls[1]![0].wire)).toEqual({...prepare, kind: "commitClose"});
    expect(view.documents.get("a")).toBe(owner);
    await act(async () => {respond("closed"); await closing;});
    expect(await closing).toBe("close");
    expect(view.retire).toHaveBeenCalledWith(owner.plugin, owner.session.instanceId, "a");
    expect(view.documents.has("a")).toBe(false);
    expect(view.postMessage).toHaveBeenCalledTimes(2);
  });

  it("keeps the remembered folder when the person cancels detach during saving", async () => {
    const view = setup();
    commitLocalFoldersConfigMutationV1(view.storage, { mutation: "attachLocalFolder", documentId: "a", pluginId: "stdio", appId: "txt", folder: { kind: "path", path: "/documents" } });
    act(() => view.result.current.detachSyncBackbone());
    expect(readLocalFolderBindingsV1(view.storage).bindings).toHaveLength(1);
    await act(async () => view.result.current.closePrompt!.onKeep());
    expect(view.result.current.closePrompt).toBeNull();
    expect(readLocalFolderBindingsV1(view.storage).bindings).toHaveLength(1);
    expect(view.documents.has("a")).toBe(true);
  });

  it("does not let an older close clear the newer close prompt", async () => {
    const view = setup();
    let first!: Promise<"close" | "stay">, second!: Promise<"close" | "stay">;
    act(() => { first = view.result.current.requestCloseDocument("a"); });
    await act(async () => { second = view.result.current.requestCloseDocument("b"); await first; });
    expect(await first).toBe("stay");
    expect(view.result.current.closePrompt?.name).toBe("b");
    await act(async () => { view.result.current.closePrompt!.onKeep(); await second; });
    expect(await second).toBe("stay");
    expect(view.result.current.closePrompt).toBeNull();
    expect(view.documents.size).toBe(2);
  });

  it("keeps a replacement generation and clears the retired generation's prompt", async () => {
    vi.useFakeTimers();
    const view = setup();
    let closing!: Promise<"close" | "stay">;
    act(() => { closing = view.result.current.requestCloseDocument("a"); });
    const replacement = view.entry("replacement");
    view.documents.set("a", replacement);
    await act(async () => { await vi.advanceTimersByTimeAsync(100); });
    expect(await closing).toBe("stay");
    expect(view.documents.get("a")).toBe(replacement);
    expect(view.result.current.closePrompt).toBeNull();
  });
});

it("does not treat a bound document with missing status as safe to detach", async () => {
  const view = setup(); delete (view.shellState.sync.syncStatusByDocumentId as Record<string, unknown>).a;
  let pending!: Promise<string>;
  await act(async () => { pending = view.result.current.requestCloseDocument("a").catch(() => "error"); });
  expect(view.result.current.closePrompt?.phase).toBe("saving");
  await act(async () => { view.result.current.closePrompt!.onKeep(); await pending; });
  expect(await pending).toBe("stay"); expect(view.documents.has("a")).toBe(true);
});
