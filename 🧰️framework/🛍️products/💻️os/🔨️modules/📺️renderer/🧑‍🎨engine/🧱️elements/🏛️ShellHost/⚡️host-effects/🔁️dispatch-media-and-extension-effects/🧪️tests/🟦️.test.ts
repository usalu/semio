import { expect, test, vi } from "vitest";
import { applyRequestMediaFramesEffect } from "../🟦️.ts";
import fixture from "./🔣️.json";

vi.mock("../../../../🛠️ShellHelpers/🎞️media-import/🟦️.ts", () => ({
  requestMediaFramesSourceV1: async () => ({ name: fixture.name, blob: new Blob() }),
  runMediaFramesV1: async (_options: unknown, _source: unknown, dispatch: (action: string, args: Record<string, unknown>) => Promise<void>) => {
    for (const callback of fixture.callbacks) await dispatch(callback.action, callback.args);
    return "done";
  },
  scheduleDispatchAction: vi.fn(),
}));

test("media callbacks wait for each started operation before dispatching the next callback", async () => {
  const pending = fixture.callbacks.map(() => ({
    waiting: Promise.withResolvers<void>(),
    completed: Promise.withResolvers<object>(),
  }));
  let nextCallback = 0;
  const handle = {
    pluginId: "remodel",
    handleAction: vi.fn(async () => {
      const callback = fixture.callbacks[nextCallback++]!;
      return { output: { operationId: callback.operation, generation: fixture.generation } };
    }),
  };
  const signal = new AbortController().signal;
  const finish = vi.fn();
  const awaitOperationSettle = vi.fn((_plugin: unknown, _instance: number, operation: bigint) => {
    const result = pending[fixture.callbacks.findIndex(callback => BigInt(callback.operation) === operation)]!;
    result.waiting.resolve();
    return result.completed.promise;
  });
  const viewState = { windowId: "editor", activeWindowKindId: "editor" };
  const session = {
    pluginId: handle.pluginId,
    instanceId: fixture.instanceId,
    app: { id: "editor", defaultModeId: "model", modes: [], windowKinds: [], commands: [] },
    viewState,
  };
  const request = applyRequestMediaFramesEffect({
    loadedPlugins: [{ handle }],
    isCurrentEffectOwner: () => true,
    resolvedTargetViewState: () => viewState,
    effect: { requestMediaFrames: { accept: ".avi", frameAction: "frame", doneAction: "done", fallbackAction: "fallback" } },
    baseSession: session,
    core: { awaitOperationSettle, documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal, progress: vi.fn(), finish }) } } },
    applyDeferredResponse: async () => {},
    effectOwner: { inputSeq: 3 },
  } as never);

  try {
    for (const [index, callback] of fixture.callbacks.entries()) {
      await Promise.race([pending[index]!.waiting.promise, request]);
      expect(awaitOperationSettle).toHaveBeenCalledTimes(index + 1);
      expect(awaitOperationSettle).toHaveBeenLastCalledWith(handle, fixture.instanceId, BigInt(callback.operation));
      expect(handle.handleAction).toHaveBeenCalledTimes(index + 1);
      expect(finish).not.toHaveBeenCalled();
      pending[index]!.completed.resolve({ operation: BigInt(callback.operation) });
    }
    await request;
    expect(finish).toHaveBeenCalledOnce();
  } finally {
    for (const result of pending) result.completed.resolve({});
    await request;
  }
});
