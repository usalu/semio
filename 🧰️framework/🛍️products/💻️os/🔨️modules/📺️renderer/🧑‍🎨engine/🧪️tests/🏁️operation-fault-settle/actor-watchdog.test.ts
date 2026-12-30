import { expect, test, vi } from "vitest";
import type { BrowserActorActionRequestV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { BrowserActorActionMailboxV1 } from "@semio-tech/framework/browser-bundle/action-handoff/requests";
import { dispatchDirectBrowserActorAction } from "../../🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts";
import base from "../../../../🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧪️tests/🧫️fixtures/🔣️.json";
import law from "../../🧱️elements/🏛️ShellHost/🏁️operation-settle/🧪️tests/⏳️queued-input/🔣️.json";

const { kind: _kind, payload: _payload, actionSequence: _actionSequence, ...address } = base.request;

function dispatch(operationId: string, pluginId: string) {
  let sent!: BrowserActorActionRequestV1;
  const mailbox = new BrowserActorActionMailboxV1(request => { sent = request; });
  const result = () => ({
    ...base.acknowledged, scope: sent.scope, verifiedSurfaceId: sent.verifiedSurfaceId,
    appChannelVersion: sent.appChannelVersion, activationGeneration: sent.activationGeneration,
    instanceId: sent.instanceId, surfaceRevision: sent.surfaceRevision, actionSequence: sent.actionSequence,
    commit: null, started: { operationId, generation: "4" },
  });
  const began = Promise.withResolvers<void>();
  const outcome = dispatchDirectBrowserActorAction({
    dispatchDirectBrowserActorCommand: async (_actor: unknown, _command: unknown, _view: unknown, _seq: unknown, observe: boolean) => {
      const admitted = mailbox.dispatchCommand({ ...address, appChannelVersion: 28 }, base.actionInvocation, base.commandViewState, observe);
      expect(mailbox.settle(result())).toBe(true);
      return admitted;
    },
    directBrowserActor: { retained: { actions: mailbox } }, uiTerminologyRef: { current: "native" },
    targetSession: { pluginId, instanceId: 1, app: { id: "editor", windowKinds: [] }, viewState: {} },
    dispatchViewState: {}, action: { controllerId: "c", action: "paintStroke", commandAddress: base.actionInvocation.address },
    dispatchExtraInstances: [], inputSeq: 1, inputOrigin: "gesture", core: { showTransientNotice() {} },
    applied: () => ({ kind: "applied" }), refuse: (reason: string) => ({ kind: "refused", reason }),
    refusalReasonForError: (error: Error) => ({ reason: "dispatch-failed", detail: error.message }), propagateFailure: false,
    operationLifecycle: {
      lifecycle: { started: () => began.resolve() }, current: () => true,
      cancel: async () => ({ kind: "applied" }),
    },
  } as never);
  const finish = () => mailbox.acceptOperationCompletion({
    kind: "browser-actor-operation-completion", scope: sent.scope, verifiedSurfaceId: sent.verifiedSurfaceId,
    appChannelVersion: sent.appChannelVersion, activationGeneration: sent.activationGeneration,
    instanceId: sent.instanceId, surfaceRevision: sent.surfaceRevision, actionSequence: sent.actionSequence,
    started: { operationId, generation: "4" },
  });
  return { outcome, began: began.promise, mailbox, finish };
}

test("unrelated actor progress cannot extend a Raster edit watchdog", async () => {
  vi.useFakeTimers();
  const first = dispatch("17", "other-editor"), raster = dispatch("18", "raster");
  try {
    await Promise.all([first.began, raster.began]);
    let rasterResult: unknown;
    void raster.outcome.then(value => { rasterResult = value; });
    await vi.advanceTimersByTimeAsync(law.watchdogMs - 1);
    expect(first.finish()).toBe(true);
    expect(await first.outcome).toEqual({ kind: "applied" });
    await vi.advanceTimersByTimeAsync(1);
    expect(rasterResult).toEqual({ kind: "refused", reason: "completion-unconfirmed" });
  } finally {
    await vi.advanceTimersByTimeAsync(law.watchdogMs);
    first.mailbox.close("done");
    raster.mailbox.close("done");
    vi.useRealTimers();
  }
});
