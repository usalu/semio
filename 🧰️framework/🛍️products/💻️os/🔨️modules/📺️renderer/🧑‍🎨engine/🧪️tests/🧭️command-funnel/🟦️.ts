/** 🧭️ The input funnel resolves a surface dispatch of a declared command to its command address once: a panel row reaches `handleCommand`, a window action stays on `handleAction`, and an undeclared id is still refused. */
import { describe, expect, it, vi } from "vitest";
import { createInputLedgerV1 } from "../../🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { runShellInput } from "../../🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts";

const withDefaults = <T extends object>(base: T): T => new Proxy(base, { get: (target, key) => (key in target ? (target as Record<PropertyKey, unknown>)[key] : vi.fn(() => undefined)) });
const output = { output: null, mutations: [], inverseGroup: { invocationId: "", mutations: [], inverseMutations: [] }, uiScope: { kind: "none" } };

function harness(role = "editor") {
  const app = {
    id: "editor",
    role,
    controllerId: "editor-controller",
    defaultModeId: "edit",
    modes: [{ id: "edit", commands: [{ id: "modeVerb", kind: "mutation", semantics: {} }] }],
    actions: [],
    commands: [{ id: "addLayer", kind: "mutation", semantics: {} }, { id: "saveArtifactFile", kind: "shell", semantics: {} }, { id: "openArtifactFile", kind: "shell", semantics: {} }],
    windowKinds: [{ id: "main", actions: [{ id: "pan", kind: "view", semantics: {} }] }],
  };
  const handleCommand = vi.fn(async () => output);
  const handleAction = vi.fn(async () => output);
  const handle = withDefaults({ pluginId: "p", handleCommand, handleAction });
  const session = { pluginId: "p", instanceId: 1, app, viewState: { activeModeId: "edit", activeWindowKindId: "main" } };
  const ledger = createInputLedgerV1();
  const notices: string[] = [];
  const documentTransfer = { saveNaturalFile: vi.fn(async () => {}), openNaturalFile: vi.fn(async () => {}), exportDocumentArchive: vi.fn(async () => {}), importDocumentArchive: vi.fn(async () => {}) };
  const send = async (verb: string) => {
    const input = { controllerId: "editor-controller", action: verb, args: { id: 1 } };
    const entry = ledger.issue(input, { windowId: null, origin: "agent" });
    const settle = (outcome: never) => { ledger.settle(outcome); return outcome; };
    const ports = withDefaults({
      requested: input, entry, session, primaryPluginId: "p", hostMode: false, panel: null,
      loadedPlugins: [{ handle, manifest: { pluginId: "p", apps: [app], commands: [] } }],
      clipboardFragmentRef: { current: null }, activeWindowIdRef: { current: null }, spawnedIdsRef: { current: [] }, extraWindowInstancesRef: { current: [] },
      tutorialPlayingRef: { current: false }, tutorialRecordingRef: { current: false }, tutorialDrivenRef: { current: { active: false } }, tutorialRecorderRef: { current: null },
      activeToolIdRef: { current: null }, activeUtilityByWindowIdRef: { current: {} }, identityRef: { current: null }, uiLocaleRef: { current: "en" }, uiTerminologyRef: { current: undefined },
      treeWindowSchedulerRef: { current: { viewStateFields: () => ({}) } }, sessionWorkRef: { current: { begin: () => () => {} } }, historyStore: { get: () => ({ entries: {} }) },
      uiLocale: "en", uiTerminology: undefined, hubIdentityGateRef: { current: undefined },
      captureDialogOrigin: () => undefined, isCurrentDialogOrigin: () => true, captureEffectOwner: () => ({ session }), isCurrentEffectOwner: () => true,
      directBrowserActorForSession: () => null, dropForSealedInstance: () => false, dropForRetiredInstance: () => false, completeIntroductionInteraction: () => {},
      applyHistoryPatch: () => {}, applyLeftoverInteractionView: () => {}, applyHostEffects: async () => {}, refreshHistorySnapshot: () => {}, observeLocalInteraction: () => {},
      awaitOperationSettle: async () => ({ operation: 0n, revision: 0n }), refusalReasonForError: (error: unknown) => ({ reason: "dispatch-failed", detail: String(error) }),
      applied: () => settle({ kind: "applied", inputSeq: entry.provenance.inputSeq } as never),
      refuse: (reason: string, detail?: string) => settle({ kind: "refused", inputSeq: entry.provenance.inputSeq, reason, retryable: false, detail } as never),
      core: withDefaults({ contributorInstancesRef: { current: new Map() }, documentLoadGateRef: { current: { loading: () => false } }, showTransientNotice: (text: string) => notices.push(text), documentTransferRef: { current: documentTransfer }, shellStateRef: { current: { pluginRuntime: { session } } } }),
      propagateFailure: false, lifecycle: undefined, requiredOperationOwner: undefined, submittedOrigin: undefined, onAction: async () => { throw new Error("no follow-up"); },
    });
    return runShellInput(ports as never);
  };
  return { send, handleCommand, handleAction, notices, documentTransfer };
}

describe("🧭️ input funnel command resolution", () => {
  it("routes a panel row of a declared app command through handleCommand with its address", async () => {
    const { send, handleCommand, handleAction } = harness();
    expect((await send("addLayer")).kind).toBe("applied");
    expect(handleAction).not.toHaveBeenCalled();
    expect(handleCommand).toHaveBeenCalledTimes(1);
    expect(JSON.parse((handleCommand.mock.calls[0] as unknown as [number, string])[1])).toEqual({ address: { owner: { app: { pluginId: "p", appId: "editor" } }, commandId: "addLayer" }, arguments: { id: 1 } });
  });

  it("routes a declared command of the active mode to the mode owner", async () => {
    const { send, handleCommand } = harness();
    expect((await send("modeVerb")).kind).toBe("applied");
    expect(JSON.parse((handleCommand.mock.calls[0] as unknown as [number, string])[1]).address.owner).toEqual({ mode: { pluginId: "p", appId: "editor", modeId: "edit" } });
  });

  it("lets the shell perform Save and Open as declared commands without reaching the program", async () => {
    const { send, handleCommand, handleAction, documentTransfer } = harness();
    expect((await send("saveArtifactFile")).kind).toBe("applied");
    expect((await send("openArtifactFile")).kind).toBe("applied");
    expect(documentTransfer.saveNaturalFile).toHaveBeenCalledTimes(1);
    expect(documentTransfer.openNaturalFile).toHaveBeenCalledTimes(1);
    expect(handleCommand).not.toHaveBeenCalled();
    expect(handleAction).not.toHaveBeenCalled();
  });

  it("keeps a window action on the action port", async () => {
    const { send, handleCommand, handleAction } = harness();
    await send("pan");
    expect(handleCommand).not.toHaveBeenCalled();
    expect(handleAction).toHaveBeenCalledTimes(1);
  });

  it("refuses a mutation command of a viewer as viewer-read-only", async () => {
    const { send, handleCommand, notices } = harness("viewer");
    expect(await send("addLayer")).toMatchObject({ kind: "refused", reason: "viewer-read-only" });
    expect(handleCommand).not.toHaveBeenCalled();
    expect(notices).toHaveLength(1);
  });

  it("still refuses an undeclared id", async () => {
    const { send, handleCommand, handleAction } = harness();
    const outcome = await send("nothingDeclared");
    expect(outcome).toMatchObject({ kind: "refused", reason: "undeclared-action" });
    expect(handleCommand).not.toHaveBeenCalled();
    expect(handleAction).not.toHaveBeenCalled();
  });
});
