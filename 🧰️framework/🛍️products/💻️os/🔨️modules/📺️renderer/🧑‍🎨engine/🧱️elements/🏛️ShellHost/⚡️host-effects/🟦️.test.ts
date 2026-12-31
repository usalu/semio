import { expect, test } from "bun:test";
import feedback from "../../../🧪️tests/🎞️editor-feedback/feedback.json";
import { createElement } from "react";
import { renderToString } from "react-dom/server";
import { encodePackValue } from "@semio-tech/framework/packs";
import { decodeBackboneWorkerRequest } from "@semio-tech/framework/backbone";
import receipt from "./actor-refresh.json";
import { SemioFaultError } from "@semio-tech/framework";
import { dispatchDirectBrowserActorAction } from "../🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts";
const { useBrowserActorViewAndContextMenu } = await import("../🎮️focus-and-input/⌨️registers-and-context-menu/🟦️.tsx");
const { useApplyHostEffects } = await import("./🟦️.ts");
const { useRequestServiceOperationState } = await import("../🛫️spawned-session/🟢️request-service-operation/🟦️.ts");
function fixture(sealed: boolean) {
  const notices: string[] = [];
  const ref = { current: async () => {} };
  const core: any = { applyHostEffectsRef: ref, contributorInstancesRef: { current: new Map() }, sealedInstancesRef: { current: { sealed: () => sealed } }, dropForSealedInstance: () => sealed, isCurrentEffectOwner: () => true, uiLocaleRef: { current: "en" }, showTransientNoticeRef: { current: (message: string) => notices.push(message) }, dispatch: () => {}, shellStateRef: { current: { pluginRuntime: { session: null } } }, sessionRef: { current: null }, spawnedAppsRef: { current: [] } };
  renderToString(createElement(() => { useApplyHostEffects(core); return null; }));
  const session: any = { pluginId: "p", instanceId: "i", viewState: {}, app: { windowKinds: [] } };
  const owner: any = { plugin: {}, presentation: {}, browserActor: { refresh: () => true } };
  return { core, session, owner, notices };
}
test("the actual executor proves an observed notification and refuses a sealed owner", async () => {
  const live = fixture(false); let result = "unavailable";
  await live.core.applyHostEffectsRef.current([{ notify: { message: "done" } }], live.session, { kind: "none" }, live.owner, undefined, (value: string) => { result = value; });
  expect(live.notices).toEqual(["done"]); expect(result).toBe("applied");
  const sealed = fixture(true); result = "unavailable";
  await sealed.core.applyHostEffectsRef.current([{ notify: { message: "lost" } }], sealed.session, { kind: "none" }, sealed.owner, undefined, (value: string) => { result = value; });
  expect(sealed.notices).toEqual([]); expect(result).toBe("unavailable");
});
test("a deferred effect cannot claim completion", async () => {
  const live = fixture(false); let result = "unavailable";
  await live.core.applyHostEffectsRef.current([{ setPanel: { panelJson: "{}" } }], live.session, { kind: "none" }, live.owner, undefined, (value: string) => { result = value; });
  expect(result).toBe("unavailable");
});

test("the actual executor observes refresh scheduling for a mutated actor", async () => {
  const live = fixture(false); let result = "unavailable", scheduled = 0;
  live.owner.browserActor.refresh = () => { scheduled++; return true; };
  await live.core.applyHostEffectsRef.current([], live.session, { kind: "full" }, live.owner, undefined, (value: string) => { result = value; });
  expect(scheduled).toBe(1); expect(result).toBe("applied");
  live.owner.browserActor.refresh = () => false; result = "unavailable";
  await live.core.applyHostEffectsRef.current([], live.session, { kind: "full" }, live.owner, undefined, (value: string) => { result = value; });
  expect(result).toBe("unavailable");
});

test("a mutating signed result is applied only when its view update is scheduled", async () => {
  const live = fixture(false); live.core.shellStateRef.current.pluginRuntime.session = live.session;
  let scheduled = 0; live.owner.browserActor.refresh = () => { scheduled++; return true; };
  let publisher: any;
  renderToString(createElement(() => { publisher = useRequestServiceOperationState({ core: live.core, shellStateRef: live.core.shellStateRef, applyHistoryPatch: () => true } as any).publishBrowserActorResult; return null; }));
  const actor = { entry: { session: live.session }, current: () => true, retained: { actions: { watchClaimedDownload: () => {}, acknowledgePublication: () => true } } };
  const result = { outcome: "guest-applied", mutationCount: 1, hostEffects: [], historyPatches: [] };
  expect(await publisher(actor, result, live.owner)).toBe("applied"); expect(scheduled).toBe(1);
  live.owner.browserActor.refresh = () => false;
  expect(await publisher(actor, result, live.owner)).toBe("unavailable");
});

test("a refused history patch prevents an applied publication", async () => {
  const live = fixture(false); live.core.shellStateRef.current.pluginRuntime.session = live.session;
  let accept = false, calls = 0, publisher: any;
  renderToString(createElement(() => { publisher = useRequestServiceOperationState({ core: live.core, shellStateRef: live.core.shellStateRef, applyHistoryPatch: () => { calls++; return accept; } } as any).publishBrowserActorResult; return null; }));
  const actor = { entry: { session: live.session }, current: () => true, retained: { actions: { watchClaimedDownload: () => {}, acknowledgePublication: () => true } } };
  const result = { outcome: "guest-applied", mutationCount: 0, hostEffects: [], historyPatches: [Array.from(encodePackValue({ upserts: [] }))] };
  expect(await publisher(actor, result, live.owner)).toBe("unavailable");
  accept = true; expect(await publisher(actor, result, live.owner)).toBe("applied"); expect(calls).toBe(2);
});

test("expected service refusals notify only the current owner in its language", async () => {
  const operation = { requestServiceOperation: { owner: "p", serviceId: "service" } };
  const expectedNotice = { message: feedback.service.find(row => row.code === "inference.capacity")!.de, level: "info", code: "inference.capacity" };
  for (const [retire, reason] of [[false, "inference.capacity"], [true, "inference.capacity"], [false, "unexpected service fault"]] as const) {
    const live = fixture(false);
    const notices: { message: string; level: string; code: string }[] = [];
    let current = true;
    live.core.uiLocaleRef.current = "de-DE";
    live.core.inputLedgerRef = { current: { recent: () => [] } };
    live.core.documents = { documentSwitchesV1: { choiceMark: () => ({ running: false, made: 0 }) } };
    live.core.isCurrentEffectOwner = () => current;
    live.core.showTransientNoticeRef.current = (message: string, level: string, code: string) => { notices.push({ message, level, code }); };
    live.core.requestServiceOperation = async () => {
      current = !retire;
      throw new Error(reason);
    };
    renderToString(createElement(() => { useApplyHostEffects(live.core); return null; }));
    const applied = live.core.applyHostEffectsRef.current([operation], live.session, { kind: "none" }, live.owner);
    if (reason === "inference.capacity") {
      await applied;
      expect(notices).toEqual(retire ? [] : [expectedNotice]);
    } else {
      await expect(applied).rejects.toThrow(reason);
      expect(notices).toEqual([]);
    }
  }
});

test("a real focused actor refresh acknowledges its scheduled view-state post", async () => {
  const live = fixture(false);
  const entry = { session: live.session, scope: receipt.scope, clientInstanceId: receipt.clientInstanceId };
  const requests: unknown[] = [];
  const worker = { postMessage: (message: { wire: Uint8Array }) => requests.push(decodeBackboneWorkerRequest(message.wire)) };
  let current = true;
  live.core.shellStateRef.current.pluginRuntime.session = live.session;
  live.core.captureEffectOwner = () => live.owner;
  live.core.captureDialogOrigin = () => null;
  let shell!: ReturnType<typeof useRequestServiceOperationState>;
  renderToString(createElement(() => {
    live.core.postBrowserActorViewState = useBrowserActorViewAndContextMenu({
      session: live.session, resolvedTargetViewState: () => receipt.viewState,
    } as unknown as Parameters<typeof useBrowserActorViewAndContextMenu>[0]).postBrowserActorViewState;
    shell = useRequestServiceOperationState({ core: live.core, shellStateRef: live.core.shellStateRef,
      applyHistoryPatch: () => true, ensureBackboneWorker: () => worker,
    } as unknown as Parameters<typeof useRequestServiceOperationState>[0]);
    return null;
  }));
  const actor = { entry, current: () => current, retained: { actions: { watchClaimedDownload: () => {}, acknowledgePublication: () => true } } } as never;
  const owner = shell.captureBrowserActorEffectOwner(actor);
  const result = { outcome: "guest-applied", mutationCount: 1, hostEffects: [], historyPatches: [] } as never;
  const published = await shell.publishBrowserActorResult(actor, result, owner);
  expect(requests).toEqual([{ kind: "browser-actor-view-state", ...receipt }]);
  expect(published).toBe("applied");
  current = false;
  expect(owner.browserActor.refresh(live.session)).toBe(false);
  expect(requests).toHaveLength(1);
  expect(live.core.postBrowserActorViewState(worker, { ...entry, scope: undefined })).toBe(false);
  expect(requests).toHaveLength(1);
});

for (const failure of ["stale", "unavailable"]) test(`a ${failure} renderer publication never replays an acknowledged Raster command`, async () => {
  const live = fixture(false);
  live.core.shellStateRef.current.pluginRuntime.session = live.session;
  live.core.captureEffectOwner = () => live.owner;
  live.core.captureDialogOrigin = () => null;
  live.core.sessionWorkRef = { current: { begin: () => () => {} } };
  const stale = new SemioFaultError({ origin: "framework", code: "interactive-job.stale", severity: "error", message: "stale", scope: {}, retryable: true });
  live.core.applyHostEffectsRef.current = async () => { if (failure === "stale") throw stale; };
  let sendCount = 0, releaseCount = 0;
  const observations: unknown[] = [];
  const result = { outcome: "guest-applied", mutationCount: 1, hostEffects: [], historyPatches: [], started: { operationId: "7", generation: "1" } };
  const actor = {
    entry: { session: live.session, plugin: live.owner.plugin }, current: () => true,
    identity: { instanceId: 1, windowKindId: "canvas" },
    retained: { windows: new Map([["canvas", { getRevisionSnapshot: () => 1 }]]), actions: {
      dispatchCommand: async (...args: unknown[]) => { sendCount++; observations.push(args[4]); return result; }, watchClaimedDownload: () => {},
      acknowledgePublication: (reply: typeof result, status: string) => { expect(reply).toBe(result); observations.push(status); return true; },
      releaseOperationCompletion: (reply: typeof result) => { expect(reply).toBe(result); releaseCount++; },
    } },
  };
  let shell!: ReturnType<typeof useRequestServiceOperationState>;
  renderToString(createElement(() => {
    shell = useRequestServiceOperationState({ core: live.core, shellStateRef: live.core.shellStateRef, applyHistoryPatch: () => true } as never);
    return null;
  }));
  const outcome = await dispatchDirectBrowserActorAction({
    ...shell, uiTerminologyRef: { current: "native" }, directBrowserActor: actor, targetSession: live.session,
    dispatchViewState: {}, action: { controllerId: "raster", action: "paintStroke", commandAddress: { owner: { app: { pluginId: "p", appId: "editor" } }, commandId: "paintStroke" } },
    dispatchExtraInstances: [], inputSeq: 1, inputOrigin: "gesture", core: live.core,
    applied: () => ({ kind: "applied" }), refuse: (reason: string) => ({ kind: "refused", inputSeq: 1, retryable: false, reason }),
    refusalReasonForError: () => ({ reason: "dispatch-failed" }), propagateFailure: false,
  } as never);
  expect(sendCount).toBe(1);
  expect(releaseCount).toBe(1);
  expect(observations).toEqual([true, "unavailable"]);
  expect(outcome).toEqual({ kind: "refused", inputSeq: 1, retryable: false, reason: "completion-unconfirmed" });
});
