/** 🏁️ Laws of the program route's settlement: two inputs sent back to back both reach a typed ledger outcome; a stale one is rerun against the latest root a bounded number of times. */
const bunTestModule = "bun:test";
const { describe, expect, test } = await (process.versions.bun ? import(/* @vite-ignore */ bunTestModule) : import("vitest"));
import { syncShellLabelLocale } from "../../🧱️elements/🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import Ajv from "ajv";
import noticeFixture from "./🔣️.json" with { type: "json" };
import { SemioFaultError } from "@semio-tech/framework";
import { createInputLedgerV1, inputRefusedV1, type InputOriginV1, type InputRefusalReasonV1 } from "../../🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { dispatchDirectBrowserActorAction, dispatchProgramAction } from "../../🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts";
import { encodePackValue } from "@semio-tech/framework/packs";
import { encodeAppFrame } from "@semio-tech/framework/app-channel";
import { createStartedOperationObserverV1 } from "../../🧱️elements/🔌️PluginRuntime/📥️invocation-frames/started-operation.ts";
import { noteStartedOperationV1, TypedOperationRouter } from "../../🧱️elements/🔌️PluginRuntime/📬️typed-result/🟦️.ts";
import { cancelOperationTaskV1, operationTasksSnapshotV1 } from "../../🧱️elements/🏛️ShellHost/🏁️operation-settle/🧵️tasks/🟦️.ts";
import type { ActionDispatchLifecycleV1 } from "@semio-tech/framework";

const stale = new SemioFaultError({ origin: "framework", code: "interactive-job.stale", severity: "error", message: "stale", scope: {}, retryable: true });

function harness(currentOwner = true) {
  const ledger = createInputLedgerV1();
  type Settler = (completion: { readonly operation: bigint; readonly revision: bigint; readonly fault?: SemioFaultError } | null) => void;
  const pending = new Map<string, Settler[]>();
  const settlers = { get: (id: string): Settler | undefined => pending.get(id)?.shift() };
  const notices: string[] = [];
  const refusalLevels: string[] = [];
  let throwStale = 0, invocations = 0;
  let throwNotice = false, earlyCompletion = false, live = currentOwner;
  const completions = new Set<(event: { instanceId: number; operation: bigint }) => void>();
  const cancellations: unknown[] = [];
  const emit = (operation: bigint) => { for (const listener of [...completions]) listener({ instanceId: 1, operation }); };
  const plugin = {
    handleCommand: async (_instance: number, invocation: string) => { invocations += 1; if (throwStale > 0) { throwStale -= 1; throw stale; } if (throwNotice) throw new SemioFaultError({ origin: "app", code: "sample.frame.invalid", severity: "error", message: "invalid frame", scope: {}, retryable: false }); if (earlyCompletion) emit(BigInt(JSON.parse(invocation).arguments.operation)); return ({ output: { operationId: JSON.parse(invocation).arguments.operation, generation: "1" }, historyPatch: undefined, requestedEffects: [], uiScope: undefined }); },
    handleAction: async () => { throw new Error("commands only"); },
    subscribeOperationTerminals: () => () => {},
    subscribeOperationCompletions: (_instance: number, listener: (event: { instanceId: number; operation: bigint }) => void) => { completions.add(listener); return () => { completions.delete(listener); }; },
  };
  const dispatch = (operation: string, origin: InputOriginV1 = "user", passiveLoadCancellation?: (fault: string) => boolean, lifecycle?: ActionDispatchLifecycleV1, verb = "setFilterModule", historyMoves = true) => {
    const stepApplied = verb !== "redo";
    let rows = { "edit:1": { applied: stepApplied } };
    const action = { controllerId: "c", action: verb, commandAddress: { owner: { app: { pluginId: "sourcing", appId: "editor" } }, commandId: verb }, args: { operation } } as const;
    const entry = ledger.issue(action, { windowId: null, origin });
    const outcomeOf = (outcome: Parameters<typeof ledger.settle>[0]) => { ledger.settle(outcome); return outcome; };
    return dispatchProgramAction({
      sessionWorkRef: { current: { begin: () => () => {} } },
      isCurrentEffectOwner: () => live,
      applyHistoryPatch: () => {},
      applyLeftoverInteractionView: () => {},
      historyStore: { get: () => ({ "sourcing#1": { entries: rows } }) },
      refreshHistorySnapshot: async () => { if (historyMoves) rows = { "edit:1": { applied: !stepApplied } }; },
      uiLocale: "en",
      applyHostEffects: async () => {},
      observeLocalInteraction: () => {},
      awaitOperationSettle: (_handle: unknown, _instance: number, id: bigint | undefined) => new Promise<never>(resolve => { const queue = pending.get(String(id)) ?? []; queue.push(resolve as Settler); pending.set(String(id), queue); }),
      uiTerminologyRef: { current: undefined },
      dropForSealedInstance: () => false,
      dropForRetiredInstance: () => false,
      targetSession: { pluginId: "sourcing", instanceId: 1, app: { id: "editor", windowKinds: [], faultNotices: [{ code: "sample.frame.invalid", label: { native: { en: "Frame invalid", de: "Rahmen ungültig" }, reuse: { en: "Frame invalid", de: "Rahmen ungültig" } } }] }, viewState: {} },
      plugin,
      dispatchViewState: {},
      action,
      dispatchExtraInstances: [],
      dispatchWindowId: undefined,
      entry,
      actionOwner: {},
      lifecycle,
      onAction: async (action: unknown) => { cancellations.push(action); return { kind: "applied", inputSeq: 0 }; },
      actionOrigin: undefined,
      hostWindowId: undefined,
      passiveLoadCancellation,
      core: { localSourceOwnerRef: { current: null }, showTransientNotice: (text: string) => notices.push(text), isViewerReadOnlyFault: () => false, isMutationRejectedFault: () => false },
      applied: () => outcomeOf({ kind: "applied", inputSeq: entry.provenance.inputSeq }),
      refuse: (reason: InputRefusalReasonV1, detail?: string, _notified?: boolean, diagnostic?: Parameters<typeof inputRefusedV1>[3], _draft?: unknown, level?: string) => { refusalLevels.push(level ?? "warning"); return outcomeOf(inputRefusedV1(entry.provenance.inputSeq, reason, detail, diagnostic)); },
      refusalReasonForError: (error: unknown) => ({ reason: "dispatch-failed", detail: String(error) }),
      propagateFailure: false,
    } as never);
  };
  return { dispatch, settlers, ledger, notices, refusalLevels, cancellations, emit, retire: () => { live = false; }, completeEarly: () => { earlyCompletion = true; }, subscriptions: () => completions.size, failNotice: () => { throwNotice = true; }, failNextInvocations: (count: number) => { throwStale = count; }, invocations: () => invocations };
}

test("titled operation remains cancellable until its real completion", async () => {
  const h = harness();
  const run = h.dispatch("81", "user", undefined, { taskTitle: "Image edit", started: () => {} });
  await new Promise(resolve => setTimeout(resolve, 350));
  const task = operationTasksSnapshotV1().find(row => row.title === "Image edit");
  expect(task?.owner).toBe("sourcing");
  expect(task?.actionId).toBe("setFilterModule");
  expect(cancelOperationTaskV1(task!.id)).toBe(true);
  await Promise.resolve();
  expect(h.cancellations).toMatchObject([{ action: "cancelTypedOperation", args: { operationId: "0000000000000051", generation: "0000000000000001" } }]);
  h.settlers.get("81")!(null);
  expect((await run).kind).toBe("refused");
  expect(operationTasksSnapshotV1().some(row => row.id === task!.id)).toBe(true);
  h.emit(82n);
  expect(operationTasksSnapshotV1().some(row => row.id === task!.id)).toBe(true);
  h.emit(81n);
  expect(operationTasksSnapshotV1().some(row => row.id === task!.id)).toBe(false);
  expect(h.subscriptions()).toBe(0);
});

test("retired owner cannot cancel its previously admitted task", async () => {
  const h = harness();
  const run = h.dispatch("83", "user", undefined, { taskTitle: "Retiring edit", started: () => {} });
  await new Promise(resolve => setTimeout(resolve, 350));
  const task = operationTasksSnapshotV1().find(row => row.title === "Retiring edit");
  expect(task).toBeDefined();
  h.retire();
  expect(cancelOperationTaskV1(task!.id)).toBe(false);
  expect(h.cancellations).toHaveLength(0);
  expect(operationTasksSnapshotV1().some(row => row.id === task!.id)).toBe(false);
  h.settlers.get("83")!(null);
  expect((await run).kind).toBe("refused");
  expect(h.subscriptions()).toBe(0);
});

test("stale retry replaces its titled task with the new admitted operation", async () => {
  const h = harness();
  const run = h.dispatch("84", "user", undefined, { taskTitle: "Retry edit", started: () => {} });
  await new Promise(resolve => setTimeout(resolve, 350));
  const first = operationTasksSnapshotV1().find(row => row.title === "Retry edit");
  expect(first).toBeDefined();
  h.settlers.get("84")!({ operation: 84n, revision: 0n, fault: stale });
  await new Promise(resolve => setTimeout(resolve, 350));
  const second = operationTasksSnapshotV1().find(row => row.title === "Retry edit");
  expect(second).toBeDefined();
  expect(second!.id).not.toBe(first!.id);
  expect(h.subscriptions()).toBe(1);
  h.settlers.get("84")!({ operation: 84n, revision: 2n });
  expect((await run).kind).toBe("applied");
  expect(h.subscriptions()).toBe(0);
  expect(operationTasksSnapshotV1().some(row => row.title === "Retry edit")).toBe(false);
});

test("completion arriving during dispatch does not leave a titled task", async () => {
  const h = harness(); h.completeEarly();
  const run = h.dispatch("82", "user", undefined, { taskTitle: "Bildbearbeitung", started: () => {} });
  await new Promise(resolve => setTimeout(resolve, 0));
  h.settlers.get("82")!({ operation: 82n, revision: 1n });
  expect((await run).kind).toBe("applied");
  expect(h.subscriptions()).toBe(0);
  expect(operationTasksSnapshotV1().some(row => row.title === "Bildbearbeitung")).toBe(false);
});

describe("program route settlement", () => {
  for (const row of noticeFixture.staleAfterCompletion) test(`${row.action} reported stale once it completed is sent ${row.sent} time(s)`, async () => {
    const { dispatch, settlers, invocations } = harness();
    const run = dispatch("500", "user", undefined, undefined, row.action);
    await new Promise(resolve => setTimeout(resolve, 0));
    settlers.get("500")!({ operation: 500n, revision: 0n, fault: stale });
    await new Promise(resolve => setTimeout(resolve, 0));
    settlers.get("500")?.({ operation: 500n, revision: 1n });
    expect((await run).kind).toBe("applied");
    expect(invocations()).toBe(row.sent);
  });

  for (const row of noticeFixture.staleAfterCompletion) test(`${row.action} whose invocation reports stale is sent ${row.sent} time(s)`, async () => {
    const { dispatch, settlers, invocations, failNextInvocations } = harness();
    failNextInvocations(1);
    const run = dispatch("501", "user", undefined, undefined, row.action);
    await new Promise(resolve => setTimeout(resolve, 0));
    settlers.get("501")?.({ operation: 501n, revision: 1n });
    expect((await run).kind).toBe("applied");
    expect(invocations()).toBe(row.sent);
  });

  for (const row of noticeFixture.staleAfterCompletion.filter(entry => entry.sent === 1)) test(`${row.action} reported stale with the history unchanged is not applied and not rerun`, async () => {
    const { dispatch, settlers, invocations, notices } = harness();
    const run = dispatch("502", "user", undefined, undefined, row.action, false);
    await new Promise(resolve => setTimeout(resolve, 0));
    settlers.get("502")!({ operation: 502n, revision: 0n, fault: stale });
    expect(await run).toMatchObject({ kind: "refused", reason: "not-applied" });
    expect(invocations()).toBe(1);
    expect(notices).toHaveLength(1);
  });

  test("a stale second input reruns against the latest root and applies", async () => {
    const { dispatch, settlers, ledger } = harness();
    const first = dispatch("320");
    const second = dispatch("321");
    await new Promise(resolve => setTimeout(resolve, 0));
    settlers.get("320")!({ operation: 320n, revision: 5n });
    settlers.get("321")!({ operation: 321n, revision: 0n, fault: stale });
    await new Promise(resolve => setTimeout(resolve, 0));
    settlers.get("321")!({ operation: 321n, revision: 6n });
    const [one, two] = await Promise.all([first, second]);
    expect([one.kind, two.kind]).toEqual(["applied", "applied"]);
    expect([1, 2].map(seq => ledger.outcome(seq)?.kind)).toEqual(["applied", "applied"]);
  });

  test("eight back-to-back relative inputs are all applied even when each is stale once", async () => {
    const { dispatch, settlers } = harness();
    const runs = Array.from({ length: 8 }, (_, index) => dispatch(String(100 + index)));
    await new Promise(resolve => setTimeout(resolve, 0));
    for (let index = 0; index < 8; index += 1) {
      const id = String(100 + index);
      settlers.get(id)!({ operation: BigInt(id), revision: 0n, fault: stale });
      await new Promise(resolve => setTimeout(resolve, 0));
      settlers.get(id)!({ operation: BigInt(id), revision: BigInt(index + 1) });
    }
    expect((await Promise.all(runs)).map(outcome => outcome.kind)).toEqual(Array(8).fill("applied"));
  });

  test("an input that stays stale past the retry limit ends refused with the stale code", async () => {
    const { dispatch, settlers } = harness();
    const run = dispatch("900");
    await new Promise(resolve => setTimeout(resolve, 0));
    for (let attempt = 0; attempt < 9; attempt += 1) {
      settlers.get("900")!({ operation: 900n, revision: 0n, fault: stale });
      await new Promise(resolve => setTimeout(resolve, 0));
    }
    expect(await run).toMatchObject({ kind: "refused", reason: "dispatch-failed", detail: "interactive-job.stale" });
  });

  test("two back-to-back inputs that both complete settle both as applied", async () => {
    const { dispatch, settlers } = harness();
    const [first, second] = [dispatch("1"), dispatch("2")];
    await new Promise(resolve => setTimeout(resolve, 0));
    settlers.get("2")!({ operation: 2n, revision: 7n });
    settlers.get("1")!({ operation: 1n, revision: 6n });
    expect((await Promise.all([first, second])).map(outcome => outcome.kind)).toEqual(["applied", "applied"]);
  });
});

test("an operation a command answered with is never adopted by the call that sees its first page later", async () => {
  const { instanceId, operationId, generation, fault } = noticeFixture.startedElsewhere;
  const answer = { Invocation: { in_reply_to: 1, output: Array.from(encodePackValue({ operationId, generation })), diagnostics: [], ui_scope: [], history_patch: [], messages: [], mutations: [], inverse_group: [] } };
  const reply = { tag: "send-message", val: { target: { tag: "shell", val: instanceId }, payload: Array.from(encodeAppFrame(answer)) } };
  createStartedOperationObserverV1(instanceId, 1, ({ operationId: answered }) => noteStartedOperationV1(instanceId, BigInt(answered)), () => true)([reply]);
  const settled: bigint[] = [];
  const router = new TypedOperationRouter(() => {}, () => {}, () => true, (_receiver, operation) => { settled.push(operation); return true; });
  const later = router.open("job-completion");
  expect(later.fault({ receiver: instanceId, operation: BigInt(operationId), generation: BigInt(generation), sequence: 0, attempt: 1 }, JSON.stringify(fault))).toBe(false);
  expect(settled).toEqual([BigInt(operationId)]);
  expect(later.takeFault()).toBeNull();
});

for (const row of noticeFixture.unconfirmed) test(`an admitted operation without terminal confirmation settles as uncertain (current owner: ${row.currentOwner})`, async () => {
  const { dispatch, settlers, ledger } = harness(row.currentOwner);
  const input = dispatch(row.operation);
  await new Promise(resolve => setTimeout(resolve, 0));
  settlers.get(row.operation)!(null);
  const outcome = await input;
  const validate = new Ajv().compile({
    type: "object",
    required: ["kind", "reason", "retryable"],
    properties: { kind: { const: row.outcome.kind }, reason: { const: row.outcome.reason }, retryable: { const: row.outcome.retryable } },
    not: { required: ["commit"] },
  });
  expect(validate(outcome)).toBe(true);
  expect(ledger.outcome(1)).toMatchObject(row.outcome);
});

describe("program route admission staleness", () => {
  test("a command refused stale at admission is invoked again and applies", async () => {
    const { dispatch, settlers, failNextInvocations } = harness();
    failNextInvocations(3);
    const run = dispatch("77");
    await new Promise(resolve => setTimeout(resolve, 10));
    settlers.get("77")!({ operation: 77n, revision: 1n });
    expect((await run).kind).toBe("applied");
  });
});

describe("two quick property patches", () => {
  test("a second patch refused stale is rerun on the latest revision and both are applied", async () => {
    const { dispatch, settlers, ledger } = harness();
    const first = dispatch("501");
    const second = dispatch("502");
    await new Promise(resolve => setTimeout(resolve, 0));
    settlers.get("501")!({ operation: 501n, revision: 8n });
    settlers.get("502")!({ operation: 502n, revision: 0n, fault: stale });
    await new Promise(resolve => setTimeout(resolve, 0));
    settlers.get("502")!({ operation: 502n, revision: 9n });
    expect((await Promise.all([first, second])).map(outcome => outcome.kind)).toEqual(["applied", "applied"]);
    expect([1, 2].map(seq => ledger.outcome(seq)?.kind)).toEqual(["applied", "applied"]);
  });
});

for (const row of noticeFixture.origins) test(`declared fault respects ${row.origin} notice origin`, async () => {
  syncShellLabelLocale("en");
  const { dispatch, ledger, notices, failNotice } = harness();
  failNotice();
  const outcome = await dispatch("notice", row.origin as InputOriginV1);
  expect(outcome).toMatchObject({ kind: "refused", reason: "dispatch-failed", detail: "sample.frame.invalid: invalid frame" });
  expect(ledger.outcome(1)?.kind).toBe("refused");
  expect(notices.length).toBe(Number(row.notice));
});

for (const row of noticeFixture.origins) test(`direct guest fault respects ${row.origin} notice origin`, async () => {
  syncShellLabelLocale("en");
  const notices: string[] = [];
  const fault = new SemioFaultError({ origin: "app", code: "sample.frame.invalid", severity: "error", message: "invalid frame", scope: {}, retryable: false });
  const outcome = await dispatchDirectBrowserActorAction({
    dispatchDirectBrowserActorCommand: async () => { throw fault; },
    uiTerminologyRef: { current: "native" }, directBrowserActor: {},
    targetSession: { pluginId: "sourcing", instanceId: 1, app: { id: "editor", windowKinds: [], faultNotices: [{ code: "sample.frame.invalid", label: { native: { en: "Frame invalid", de: "Rahmen ungültig" }, reuse: { en: "Frame invalid", de: "Rahmen ungültig" } } }] }, viewState: {} },
    dispatchViewState: {}, action: { controllerId: "c", action: "setCamera", commandAddress: { owner: { app: { pluginId: "sourcing", appId: "editor" } }, commandId: "setCamera" } }, dispatchExtraInstances: [], dispatchWindowId: undefined, inputSeq: 1, inputOrigin: row.origin,
    applied: () => ({ kind: "applied", inputSeq: 1 }), refuse: (reason: string, detail: string) => ({ kind: "refused", inputSeq: 1, reason, detail }),
    refusalReasonForError: () => ({ reason: "dispatch-failed", detail: fault.message }), core: { showTransientNotice: (text: string) => notices.push(text) }, propagateFailure: false,
  } as never);
  expect(outcome).toMatchObject({ kind: "refused", reason: "dispatch-failed", detail: "sample.frame.invalid: invalid frame" });
  expect(notices.length).toBe(Number(row.notice));
});

test("the neutral notice decisions agree with an independent JSON Schema validator", () => {
  const validate = new Ajv().compile({ type: "object", properties: { origin: { type: "string" }, notice: { type: "boolean" } }, required: ["origin", "notice"], additionalProperties: false, oneOf: [
    { properties: { origin: { enum: ["user", "tutorial", "replay"] }, notice: { const: true } } },
    { properties: { origin: { enum: ["gesture", "guest", "tick", "agent"] }, notice: { const: false } } },
  ] });
  for (const row of noticeFixture.origins) expect(validate(row), row.origin).toBe(true);
});

for (const correlated of [false, true]) test(`settled cancellation remains refused with ${correlated ? "debug" : "warning"} correlation`, async () => {
  const { dispatch, settlers, ledger, refusalLevels } = harness();
  const run = dispatch("199", "tick", () => correlated);
  await new Promise(resolve => setTimeout(resolve, 0));
  const fault = new SemioFaultError({ origin: "framework", code: "interactive-job.cancelled", severity: "error", message: "cancelled", scope: {}, retryable: false });
  settlers.get("199")!({ operation: 199n, revision: 1n, fault });
  const outcome = await run;
  expect(outcome).toMatchObject({ kind: "refused", reason: "dispatch-failed", detail: "interactive-job.cancelled", diagnostic: { code: "interactive-job.cancelled", message: "cancelled" } });
  expect(ledger.outcome(1)).toEqual(outcome);
  expect(refusalLevels).toEqual([correlated ? "debug" : "warning"]);
});
