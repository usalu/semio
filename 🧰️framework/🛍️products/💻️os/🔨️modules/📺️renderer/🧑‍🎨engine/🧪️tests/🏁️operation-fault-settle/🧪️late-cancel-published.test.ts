/** 🕰️ Laws of a cancellation that lost to a durable publication: only the exact literal `false` for a well-formed cancellation of the current owner is an informational not-applied refusal; every other result is untouched. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { syncShellLabelLocale } from "../../🧱️elements/🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { dispatchProgramAction } from "../../🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

type Row = (typeof fixture.lateCancel)[number];

async function exercise(row: Row, locale: "en" | "de") {
  syncShellLabelLocale(locale);
  let current = true;
  let effects = 0;
  const notices: string[] = [];
  const outcome = await dispatchProgramAction({
    sessionWorkRef: { current: { begin: () => () => {} } },
    isCurrentEffectOwner: () => current,
    applyHistoryPatch: () => {},
    applyLeftoverInteractionView: () => {},
    historyStore: { get: () => ({ entries: {} }) },
    refreshHistorySnapshot: () => {},
    applyHostEffects: async () => { effects += 1; current = row.current; },
    observeLocalInteraction: () => {},
    awaitOperationSettle: async () => null,
    uiTerminologyRef: { current: "native" },
    uiLocale: locale,
    dropForSealedInstance: () => false,
    dropForRetiredInstance: () => false,
    targetSession: { pluginId: "raster", instanceId: 7, app: { id: "editor", modes: [], windowKinds: [], commands: [], faultNotices: [] }, viewState: {} },
    plugin: { handleAction: async () => ({ output: row.output, historyPatch: undefined, requestedEffects: [], uiScope: undefined }), subscribeOperationCompletions: () => () => {} },
    dispatchViewState: {},
    action: { controllerId: "c", action: row.action, args: row.args },
    dispatchExtraInstances: [],
    dispatchWindowId: undefined,
    entry: { provenance: { origin: "user", inputSeq: 1 } },
    actionOwner: {},
    lifecycle: undefined,
    onAction: async () => { throw new Error("no follow-up"); },
    actionOrigin: null,
    hostWindowId: undefined,
    core: { localSourceOwnerRef: { current: null }, showTransientNotice: (text: string) => notices.push(text), isViewerReadOnlyFault: () => false, isMutationRejectedFault: () => false },
    applied: () => ({ kind: "applied" }),
    refuse: (reason: string, detail?: string, notified?: boolean) => ({ kind: "refused", reason, detail, notified }),
    refusalReasonForError: (error: unknown) => { throw error; },
    propagateFailure: true,
  } as never);
  return { outcome: outcome as { kind: string; reason?: string; detail?: string; notified?: boolean }, effects, notices };
}

const validate = new Ajv().compile({
  oneOf: [
    { properties: { kind: { const: "applied" } }, required: ["kind"] },
    { properties: { kind: { const: "refused" }, reason: { enum: ["not-applied", "owner-mismatch"] } }, required: ["kind", "reason"] },
  ],
});

for (const row of fixture.lateCancel) test(`published-lane cancellation ${row.id} settles as ${row.expect}`, async () => {
  const { outcome, effects, notices } = await exercise(row, "en");
  expect(effects).toBe(1);
  expect(validate(outcome)).toBe(true);
  expect(outcome.kind === "applied" ? "applied" : outcome.reason).toBe(row.expect);
  expect(notices).toHaveLength(row.notices);
  if (row.expect === "not-applied") expect(outcome).toMatchObject({ detail: "interactive-job.cancellation-already-finished", notified: true });
});

test("the published-lane cancellation notice is localized in English and German", async () => {
  const row = fixture.lateCancel[0]!;
  const english = (await exercise(row, "en")).notices;
  const german = (await exercise(row, "de")).notices;
  syncShellLabelLocale("en");
  expect(english).toHaveLength(1);
  expect(german).toHaveLength(1);
  expect(german[0]).not.toBe(english[0]);
});
