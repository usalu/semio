import { expect, test } from "bun:test";
import { SemioFaultError } from "@semio-tech/framework";
import cancelOrder from "./cancel-order.json" with { type: "json" };
import labels from "../🔣️.json" with { type: "json" };
import { dispatchProgramAction } from "../🟦️.ts";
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
