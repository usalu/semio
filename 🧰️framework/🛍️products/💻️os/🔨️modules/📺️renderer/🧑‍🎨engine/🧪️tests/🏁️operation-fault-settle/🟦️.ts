/** 🏁️ Laws of the program route's settlement: two inputs sent back to back both reach a typed ledger outcome; a stale one is rerun against the latest root a bounded number of times. */
import { describe, expect, test } from "bun:test";
import { SemioFaultError } from "@semio-tech/framework";
import { createInputLedgerV1 } from "../../🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { dispatchProgramAction } from "../../🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts";

const stale = new SemioFaultError({ origin: "framework", code: "interactive-job.stale", severity: "error", message: "stale", scope: {}, retryable: true });

function harness() {
  const ledger = createInputLedgerV1();
  type Settler = (completion: { readonly operation: bigint; readonly revision: bigint; readonly fault?: SemioFaultError }) => void;
  const pending = new Map<string, Settler[]>();
  const settlers = { get: (id: string): Settler | undefined => pending.get(id)?.shift() };
  const notices: string[] = [];
  let throwStale = 0;
  const plugin = {
    handleCommand: async (_instance: number, invocation: string) => { if (throwStale > 0) { throwStale -= 1; throw stale; } return ({ output: { operationId: JSON.parse(invocation).arguments.operation, generation: "1" }, historyPatch: undefined, requestedEffects: [], uiScope: undefined }); },
    handleAction: async () => { throw new Error("commands only"); },
  };
  const dispatch = (operation: string) => {
    const action = { controllerId: "c", action: "setFilterModule", commandAddress: { owner: { app: { pluginId: "sourcing", appId: "editor" } }, commandId: "setFilterModule" }, args: { operation } } as const;
    const entry = ledger.issue(action, { windowId: null, origin: "user" });
    const outcomeOf = (outcome: Parameters<typeof ledger.settle>[0]) => { ledger.settle(outcome); return outcome; };
    return dispatchProgramAction({
      sessionWorkRef: { current: { begin: () => () => {} } },
      isCurrentEffectOwner: () => true,
      applyHistoryPatch: () => {},
      applyLeftoverInteractionView: () => {},
      historyStore: { get: () => ({ entries: {} }) },
      refreshHistorySnapshot: () => {},
      applyHostEffects: async () => {},
      observeLocalInteraction: () => {},
      awaitOperationSettle: (_instance: number, id: bigint | undefined) => new Promise<never>(resolve => { const queue = pending.get(String(id)) ?? []; queue.push(resolve as Settler); pending.set(String(id), queue); }),
      uiTerminologyRef: { current: undefined },
      uiLocale: "en",
      dropForSealedInstance: () => false,
      dropForRetiredInstance: () => false,
      targetSession: { pluginId: "sourcing", instanceId: 1, app: { id: "editor", windowKinds: [] }, viewState: {} },
      plugin,
      dispatchViewState: {},
      action,
      dispatchExtraInstances: [],
      dispatchWindowId: undefined,
      entry,
      actionOwner: {},
      lifecycle: undefined,
      onAction: async () => { throw new Error("no follow-up"); },
      actionOrigin: undefined,
      hostWindowId: undefined,
      core: { localSourceOwnerRef: { current: null }, showTransientNotice: (text: string) => notices.push(text), isViewerReadOnlyFault: () => false, isMutationRejectedFault: () => false },
      applied: () => outcomeOf({ kind: "applied", inputSeq: entry.provenance.inputSeq }),
      refuse: (reason: string, detail?: string) => outcomeOf({ kind: "refused", inputSeq: entry.provenance.inputSeq, reason, retryable: true, detail } as never),
      refusalReasonForError: (error: unknown) => ({ reason: "dispatch-failed", detail: String(error) }),
      propagateFailure: false,
    } as never);
  };
  return { dispatch, settlers, ledger, notices, failNextInvocations: (count: number) => { throwStale = count; } };
}

describe("program route settlement", () => {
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
