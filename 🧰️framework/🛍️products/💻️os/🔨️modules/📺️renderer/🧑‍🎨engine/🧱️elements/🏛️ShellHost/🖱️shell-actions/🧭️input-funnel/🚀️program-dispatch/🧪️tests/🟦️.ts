import { expect, test } from "bun:test";
import { SemioFaultError } from "@semio-tech/framework";
import cancelOrder from "./cancel-order.json" with { type: "json" };
import actionFollowUp from "./action-follow-up.json" with { type: "json" };
import labels from "../🔣️.json" with { type: "json" };
import { dispatchDirectBrowserActorAction, dispatchProgramAction } from "../🟦️.ts";
import { GESTURE_WATCH_V1 } from "../../../../../📐️Canvas2dHost/🫥️lost-gesture/🟦️.ts";
import gestureTerminal from "./gesture-terminal.json" with { type: "json" };
import { OVERTAKEN_RETRY_LIMIT_V1 } from "../../../../🏁️operation-settle/🟦️.ts";
import { createCommitOrderV1 } from "../../../../../🔌️PluginRuntime/🤫️commit-order/🟦️.ts";

type Row = Readonly<{ applied?: boolean }>;
type Entries = Record<string, Row>;

async function press(verb: "undo" | "redo", locale: "en" | "de", before: Entries, after: Entries) {
  let entries = before;
  let runs = 0;
  const notices: string[] = [];
  const stale = new SemioFaultError({ origin: "framework", code: "interactive-job.stale", severity: "error", message: "superseded", scope: {}, retryable: false });
  const outcome = await dispatchProgramAction({
    sessionWorkRef: { current: { begin: () => () => {} } },
    core: { localSourceOwnerRef: { current: null }, showTransientNotice: (text: string) => notices.push(text) },
    isCurrentEffectOwner: () => false,
    historyStore: { get: () => ({ "p#1": { entries } }) },
    refreshHistorySnapshot: async () => { entries = after; },
    plugin: { handleAction: async () => { runs += 1; throw stale; } },
    targetSession: { pluginId: "p", instanceId: 1, app: { id: "a", commands: [], modes: [], windowKinds: [] }, viewState: {} },
    action: { action: verb },
    entry: { provenance: { origin: "user", inputSeq: 1 } },
    dispatchExtraInstances: [],
    dispatchViewState: {},
    uiLocale: locale,
    observeLocalInteraction: () => {},
    applied: () => ({ kind: "applied" }),
    refuse: (reason: string) => ({ kind: "refused", reason }),
  } as unknown as Parameters<typeof dispatchProgramAction>[0]);
  return { kind: (outcome as { kind: string }).kind, runs, notices };
}

test("a stale undo or redo counts as applied when the history moved, and is never rerun", async () => {
  expect(await press("undo", "en", { "edit:1": {} }, { "edit:1": { applied: false } })).toEqual({ kind: "applied", runs: 1, notices: [] });
  expect(await press("redo", "en", { "edit:1": { applied: false } }, { "edit:1": { applied: true } })).toEqual({ kind: "applied", runs: 1, notices: [] });
});

test("an undo of an edit the projection had not shown yet counts as done", async () => {
  expect(await press("undo", "en", { "edit:1": {} }, { "edit:1": {}, "edit:2": { applied: false } })).toEqual({ kind: "applied", runs: 1, notices: [] });
});

test("a stale undo or redo that left the history as it was is told as not done, in the person's language", async () => {
  for (const locale of ["en", "de"] as const) {
    expect(await press("undo", locale, { "edit:1": {} }, { "edit:1": {}, "edit:2": {} })).toEqual({ kind: "refused", runs: 1, notices: [labels.notTraversed.undo[locale]] });
    expect(await press("redo", locale, { "edit:1": { applied: false } }, { "edit:1": { applied: false } })).toEqual({ kind: "refused", runs: 1, notices: [labels.notTraversed.redo[locale]] });
  }
});

/** 🏁️ A program whose first `overtaken[name]` turns for an input find the document written by someone else, sharing one commit order. */
function overtakenProgram(overtaken: Readonly<Record<string, number>>, locale: "en" | "de") {
  const attempts: Record<string, number> = {}, applied: string[] = [], notices: string[] = [];
  const order = createCommitOrderV1({ polls: () => 0, busy: () => false, changed: () => Promise.resolve(), turn: () => Promise.resolve() });
  const plugin = {
    commitHold: order.hold, commitTurn: order.turn, commitSettled: order.settled, committed: order.committed,
    handleCommand: async (_instance: number, invocation: string) => {
      const name = (JSON.parse(invocation) as { address: { commandId: string } }).address.commandId;
      attempts[name] = (attempts[name] ?? 0) + 1;
      await new Promise((resolve) => setTimeout(resolve, 0));
      if (attempts[name]! <= overtaken[name]!) throw new SemioFaultError({ origin: "framework", code: "interactive-job.stale", severity: "error", message: "superseded", scope: {}, retryable: false });
      applied.push(name);
      return { output: {}, requestedEffects: [] };
    },
  };
  const press = (name: string, inputSeq: number) => dispatchProgramAction({
    sessionWorkRef: { current: { begin: () => () => {} } },
    core: { localSourceOwnerRef: { current: null }, showTransientNotice: (text: string) => notices.push(text), activeWindowIdRef: { current: null }, uiLocaleRef: { current: locale } },
    historyStore: { get: () => ({}) },
    applyHistoryPatch: () => {}, applyLeftoverInteractionView: () => {}, refreshHistorySnapshot: async () => {}, observeLocalInteraction: () => {},
    awaitOperationSettle: async () => null, isCurrentEffectOwner: () => false,
    plugin,
    targetSession: { pluginId: "p", instanceId: 1, app: { id: "a", commands: [], modes: [], windowKinds: [] }, viewState: {} },
    action: { action: name, commandAddress: { commandId: name } },
    entry: { provenance: { origin: "user", inputSeq } },
    dispatchExtraInstances: [], dispatchViewState: {}, uiLocale: locale,
    applied: () => ({ kind: "applied" }),
    refuse: (reason: string) => ({ kind: "refused", reason }),
  } as unknown as Parameters<typeof dispatchProgramAction>[0]);
  return { press, attempts, applied, notices };
}

test("an input overtaken by a write in every turn is given up after a bounded number of runs and says so in the person's language", async () => {
  for (const locale of ["en", "de"] as const) {
    const program = overtakenProgram({ paint: Number.POSITIVE_INFINITY }, locale);
    expect(await program.press("paint", 1)).toMatchObject({ kind: "refused" });
    expect(program.attempts).toEqual({ paint: OVERTAKEN_RETRY_LIMIT_V1 + 1 });
    expect(program.applied).toEqual([]);
    expect(program.notices).toEqual([labels.overtaken[locale]]);
  }
});

test("overtaken inputs are applied exactly once each and in the order they were given", async () => {
  const program = overtakenProgram({ first: OVERTAKEN_RETRY_LIMIT_V1, second: 0, third: 2 }, "en");
  await Promise.all([program.press("first", 1), program.press("second", 2), program.press("third", 3)]);
  expect(program.applied).toEqual(["first", "second", "third"]);
  expect(program.notices).toEqual([]);
});

test.each([{ generation: cancelOrder.generation, crosses: true }, { generation: "bad", crosses: false }])("typed cancellation crosses only with exact authority", async ({ generation, crosses }) => {
  const gate = Promise.withResolvers<() => void>(); let entered = false;
  const plugin = { commitHold: () => gate.promise, handleAction: async () => { entered = true; return { output: {}, requestedEffects: [] }; } };
  const result = dispatchProgramAction({ sessionWorkRef: { current: { begin: () => () => {} } }, core: { localSourceOwnerRef: { current: null }, activeWindowIdRef: { current: null } }, historyStore: { get: () => ({}) }, plugin,
    targetSession: { pluginId: "p", instanceId: 1, app: { id: "a", commands: [], modes: [], windowKinds: [] }, viewState: {} },
    action: { action: cancelOrder.action, args: { operationId: cancelOrder.operationId, generation } }, entry: { provenance: { origin: "user", inputSeq: 1 } }, dispatchExtraInstances: [], dispatchViewState: {}, uiLocale: "en",
    applyHistoryPatch: () => {}, applyLeftoverInteractionView: () => {}, refreshHistorySnapshot: async () => {}, observeLocalInteraction: () => {}, awaitOperationSettle: async () => null, isCurrentEffectOwner: () => false, applied: () => ({ kind: "applied" }), refuse: (reason: string) => ({ kind: "refused", reason }),
  } as unknown as Parameters<typeof dispatchProgramAction>[0]);
  await new Promise(resolve => setTimeout(resolve, 50));
  const beforeRelease = entered; gate.resolve(() => {}); await result;
  expect(beforeRelease).toBe(crosses);
});

test.each(actionFollowUp)("$action with custom address $custom orders the input with its own follow-up policy", async ({ action, custom, followUp }) => {
  const holds: [number, boolean, boolean][] = [];
  let released = false;
  const handle = async () => ({ output: {}, requestedEffects: [] });
  const plugin = {
    commitHold: async (instance: number, person: boolean, requested: boolean) => { holds.push([instance, person, requested]); return () => { released = true; }; },
    handleAction: handle, handleCommand: handle,
  };
  await dispatchProgramAction({ sessionWorkRef: { current: { begin: () => () => {} } }, core: { localSourceOwnerRef: { current: null }, activeWindowIdRef: { current: null } }, historyStore: { get: () => ({}) }, plugin,
    targetSession: { pluginId: "p", instanceId: 1, app: { id: "a", commands: [], modes: [], windowKinds: [] }, viewState: {} },
    action: { action, ...(custom ? { commandAddress: { commandId: action } } : {}) }, entry: { provenance: { origin: "user", inputSeq: 1 } }, dispatchExtraInstances: [], dispatchViewState: {}, uiLocale: "en",
    applyHistoryPatch: () => {}, applyLeftoverInteractionView: () => {}, refreshHistorySnapshot: async () => {}, observeLocalInteraction: () => {}, awaitOperationSettle: async () => null,
    isCurrentEffectOwner: () => false, applied: () => ({ kind: "applied" }), refuse: (reason: string) => ({ kind: "refused", reason }),
  } as unknown as Parameters<typeof dispatchProgramAction>[0]);
  expect(holds).toEqual([[1, true, followUp]]);
  expect(released).toBe(true);
});

test.each(gestureTerminal)("a signed canvas release observes its own terminal without delaying input when $case", async ({ publication, ended, current, fault }) => {
  const traces: string[] = [], subscriptions = Promise.withResolvers<(completion: unknown) => void>();
  const started = { operationId: "7", generation: "5" };
  let ownerCurrent = true;
  const admitted = { outcome: "guest-applied", started, commit: null };
  const watch = { kept: () => traces.push("kept"), lost: () => traces.push("lost"), answered() {} };
  const actor = {
    retained: { actions: { watchOperationCompletion(result: unknown, accept: (completion: unknown) => void) {
      expect(result).toBe(admitted);
      subscriptions.resolve(accept);
      return () => traces.push("released");
    } } },
  };
  const release = dispatchDirectBrowserActorAction({
    dispatchDirectBrowserActorCommand: async (...args: unknown[]) => { traces.push(args[4] ? "observed" : "unobserved"); return admitted; },
    uiTerminologyRef: { current: "native" }, directBrowserActor: actor,
    targetSession: { pluginId: "draw", instanceId: 2, app: { id: "editor", commands: [], windowKinds: [] }, viewState: {} },
    dispatchViewState: {}, action: { action: "canvasPointerUp", commandAddress: { commandId: "canvasPointerUp" }, args: { [GESTURE_WATCH_V1]: watch } },
    dispatchExtraInstances: [], inputSeq: 13, inputOrigin: "gesture", core: { uiLocaleRef: { current: "en" } },
    applied: () => ({ kind: "applied" }), refuse: (reason: unknown) => ({ kind: "refused", reason }),
    refusalReasonForError: () => ({ reason: "dispatch-failed" }), propagateFailure: true,
    operationLifecycle: { lifecycle: undefined, current: () => ownerCurrent, cancel: () => {} },
  } as unknown as Parameters<typeof dispatchDirectBrowserActorAction>[0]);
  expect(await release).toEqual({ kind: "applied" });
  expect(traces).toEqual(["observed"]);
  const accept = await subscriptions.promise;
  ownerCurrent = current;
  accept({ started, ...(publication ? { artifactPublished: true } : {}), ...(fault !== undefined ? { fault } : {}) });
  expect(traces).toEqual(ended === null ? ["observed"] : ["observed", ended]);
});

test.each(gestureTerminal.filter(row => row.current && row.fault === undefined))("an ordinary Draw release only trusts the completed artifact when $case", async ({ publication, ended }) => {
  const marks: string[] = [];
  let count = 4;
  const started = { operationId: "7", generation: "5" };
  const watch = {
    kept: () => marks.push("kept"),
    lost: () => marks.push("lost"),
    answered: (entered: () => boolean) => marks.push(entered() ? "unrelated edit counted" : "waiting"),
  };
  const traces: bigint[] = [];
  const result = await dispatchProgramAction({
    sessionWorkRef: { current: { begin: () => () => {} } },
    core: { localSourceOwnerRef: { current: null }, activeWindowIdRef: { current: null } },
    historyStore: { get: () => ({ "draw#2": { editCount: count, entries: {} } }) },
    applyHistoryPatch: () => {}, applyLeftoverInteractionView: () => {}, refreshHistorySnapshot: async () => {},
    observeLocalInteraction: () => {}, isCurrentEffectOwner: () => false,
    awaitOperationSettle: async (_plugin: unknown, _instance: number, operation: bigint) => {
      traces.push(operation);
      count++;
      return { operation, revision: 19n, ...(publication ? { artifactPublished: true } : {}) };
    },
    plugin: { handleCommand: async () => ({ output: started, requestedEffects: [] }) },
    targetSession: { pluginId: "draw", instanceId: 2, app: { id: "editor", commands: [], modes: [], windowKinds: [] }, viewState: {} },
    action: { action: "canvasPointerUp", commandAddress: { commandId: "canvasPointerUp" }, args: { [GESTURE_WATCH_V1]: watch } },
    entry: { provenance: { origin: "gesture", inputSeq: 13 } }, dispatchExtraInstances: [], dispatchViewState: {}, uiLocale: "en",
    applied: () => ({ kind: "applied" }), refuse: (reason: unknown) => ({ kind: "refused", reason }),
  } as unknown as Parameters<typeof dispatchProgramAction>[0]);
  expect(result).toEqual({ kind: "applied" });
  expect(traces).toEqual([7n]);
  expect(marks).toEqual([ended]);
});
