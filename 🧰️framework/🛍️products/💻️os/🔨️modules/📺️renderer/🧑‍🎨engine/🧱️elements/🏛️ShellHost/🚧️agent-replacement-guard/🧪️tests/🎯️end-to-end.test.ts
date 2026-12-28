/** 🧪️ The replacement guard across the real agent route, program dispatch and host effects: a late `LoadDocument`, a person's own load and the shell preview. */
import { describe, expect, test } from "bun:test";
import { createElement } from "react";
import { renderToString } from "react-dom/server";
import { LIVE_REPLACEMENT_WARNING_V1 } from "@semio-tech/framework/mcp/channel";

import { createAgentArtifactRouteV1 } from "../../🌉️agent-artifact-route/🟦️.ts";
import { useApplyHostEffects } from "../../⚡️host-effects/🟦️.ts";
import { createDocumentSwitchesV1 } from "../../🔀️document-switch/🟦️.ts";
import { dispatchProgramAction } from "../../🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts";
import { createInputLedgerV1, type ShellInputActionV1 } from "../../🎯️input-ledger/🟦️.ts";
import { claimShellInputSequenceBaseV1, issueShellInputV1 } from "../🟦️";

const load = (operation: bigint) => ({ loadDocument: { pack: [1], spr: [2] }, operationOrigin: { receiver: 2, operation, generation: 1n } });

function shell(options: { readonly operation: bigint; readonly immediate?: boolean; readonly replaces?: boolean }) {
  const loads: string[] = [];
  const notices: string[] = [];
  const previews: unknown[] = [];
  const app = { id: "note", label: "Note", controllerId: "note-controller", modes: [], windowKinds: [{ id: "editor", bodyKey: "editor", actions: [{ id: "loadExample", semantics: { effects: { destructive: true } } }] }] };
  const session = { pluginId: "note", instanceId: 2, app, viewState: { locale: "en", terminology: "native", windowId: "editor", activeWindowKindId: "editor" } };
  const plugin = {
    pluginId: "note",
    loadAppDocumentArchive() {},
    readHistory: async () => ({ cursor: 1, upserts: [{ seq: 1, actionId: "edit-1" }] }),
    previewReplacement: async (_instance: number, invocation: unknown) => {
      previews.push(invocation);
      return options.replaces ?? true;
    },
    handleAction: async () => ({ output: { operationId: String(options.operation), generation: "1" }, requestedEffects: options.immediate ? [load(options.operation)] : [] }),
    subscribeOperationCompletions: () => () => {},
  };
  const controller = new AbortController();
  const ownerOf = (inputSeq: number | null) => ({ plugin, session, inputSeq, browserActor: { refresh() {} } });
  const core: any = {
    documents: { documentSwitchesV1: createDocumentSwitchesV1() }, isViewerReadOnlyFault: () => false,
    loadedPlugins: [{ handle: plugin }], uiTerminologyRef: { current: {} }, uiLocaleRef: { current: "en" },
    historyStore: { get: () => ({}), update() {} }, loadDocumentPair: async () => { loads.push("load"); return true; },
    isCurrentEffectOwner: () => true, refreshHistorySnapshot: async () => {},
    captureEffectOwner: () => ownerOf(null), dropForSealedInstance: () => false, sealedInstancesRef: { current: { sealed: () => false } },
    openDocumentSessionsRef: { current: new Map() }, contributorInstancesRef: { current: new Map() },
    documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: controller.signal, progress() {}, finish() {} }), notifyDocumentTransfer() {} } },
    documentLoadGateRef: { current: { markCancelling() {}, cancelling: () => false } },
    operationDocumentLoads: { begin: () => ({ signal: controller.signal, progress() {}, markCancelling() {}, finish() {} }) },
    focusedExampleProgramRef: { current: null }, exampleBeforePickByProgramRef: { current: new Map() }, committedExamplesByProgramRef: { current: new Map() },
    applyHostEffectsRef: { current: null }, spawnedAppsRef: { current: [] }, sessionRef: { current: session }, dispatch() {},
    showTransientNoticeRef: { current: (text: string) => notices.push(text) }, showTransientNotice() {}, localSourceOwnerRef: { current: null },
  };
  function Harness() { useApplyHostEffects(core); return null; }
  renderToString(createElement(Harness));

  const ledger = createInputLedgerV1({ seqBase: claimShellInputSequenceBaseV1() });
  const onAction = async (requested: ShellInputActionV1) => {
    const entry = issueShellInputV1(ledger, requested, { windowId: "editor", origin: requested.provenance?.origin ?? "user" });
    const inputSeq = entry.provenance.inputSeq;
    return dispatchProgramAction({
      sessionWorkRef: { current: { begin: () => () => {} } }, isCurrentEffectOwner: () => true, applyHistoryPatch() {}, applyLeftoverInteractionView() {},
      historyStore: core.historyStore, refreshHistorySnapshot() {}, applyHostEffects: core.applyHostEffects, observeLocalInteraction() {},
      awaitOperationSettle: async () => ({ operation: options.operation, revision: 1n }), uiTerminologyRef: core.uiTerminologyRef, uiLocale: "en",
      dropForSealedInstance: () => false, dropForRetiredInstance: () => false, targetSession: session, plugin, dispatchViewState: session.viewState,
      action: requested, dispatchExtraInstances: [], dispatchWindowId: "editor", entry, actionOwner: ownerOf(inputSeq), lifecycle: undefined, onAction,
      actionOrigin: undefined, hostWindowId: "editor", core,
      applied: () => ({ kind: "applied", inputSeq }), refuse: (reason: string) => ({ kind: "refused", inputSeq, reason }),
      refusalReasonForError: (error: unknown) => ({ reason: "dispatch-failed", detail: String(error) }), propagateFailure: true,
    } as unknown as Parameters<typeof dispatchProgramAction>[0]);
  };
  const route = createAgentArtifactRouteV1({
    agentDeferredPlansRef: { current: new Map() }, sessionRef: { current: session }, spawnedAppsRef: { current: [] },
    loadedPluginsRef: { current: [{ manifest: { apps: [app], commands: [] }, handle: plugin }] }, onActionRef: { current: onAction }, activeWindowIdRef: { current: "editor" },
    ownsWindow: (instanceId: string, pluginId: string, windowId: string) => instanceId === "2" && pluginId === "note" && windowId === "editor",
  } as unknown as Parameters<typeof createAgentArtifactRouteV1>[0]);
  let seq = 0n;
  const send = async (command: unknown): Promise<any> => (await route({ seq: ++seq, instanceId: "2", command } as Parameters<typeof route>[0], () => {}))[0];
  const prepare = async (txnId: string) => {
    const preview = await send({ kind: "pureCommand", capabilityId: "note.note.loadExample", input: {}, ownerPluginId: "note", ownerWindowId: "editor", ownerArtifactRef: "note:note:2" });
    expect(preview.kind).toBe("emit");
    expect((await send({ kind: "transactionPrepare", txnId, ops: preview.ops })).kind).toBe("transactionPrepared");
    return preview;
  };
  const arriveLate = () => core.applyHostEffects([load(options.operation)], session, { kind: "none" }, ownerOf(null));
  return { send, prepare, arriveLate, onAction, loads, notices, previews };
}

describe("agent replacement guard end to end", () => {
  test("an unapproved agent run holds a load that arrives after its reply", async () => {
    const world = shell({ operation: 101n });
    await world.prepare("late");
    expect(await world.send({ kind: "transactionCommit", txnId: "late" })).toMatchObject({ kind: "transactionCommitted", followUp: true });
    const follow = async () => (await world.send({ kind: "readDecodedState", query: { followUp: "late" } })).state.state;
    expect(await follow()).toBe("running");
    await world.arriveLate();
    expect(world.loads).toEqual([]);
    expect(world.notices.join(" ")).toContain("Not loaded");
    expect(await follow()).toBe("held");
  });

  test("a load inside the dispatch is refused as approval required, and approval lets it through", async () => {
    const world = shell({ operation: 102n, immediate: true });
    await world.prepare("held");
    expect(await world.send({ kind: "transactionCommit", txnId: "held" })).toMatchObject({ kind: "error", code: "approval.required" });
    expect(world.loads).toEqual([]);
    expect((await world.send({ kind: "approveReplacement", txnId: "held" })).kind).toBe("transactionPrepared");
    expect((await world.send({ kind: "transactionCommit", txnId: "held" })).kind).toBe("transactionCommitted");
    expect(world.loads).toEqual(["load"]);
  });

  test("a person's own load is never held, however late it arrives", async () => {
    const world = shell({ operation: 103n });
    expect((await world.onAction({ controllerId: "note-controller", action: "loadExample", args: {} })).kind).toBe("applied");
    await world.arriveLate();
    expect(world.loads).toEqual(["load"]);
    expect(world.notices).toEqual([]);
  });

  test("the agent run of one shell holds nothing in another shell of the same page", async () => {
    const agent = shell({ operation: 106n });
    const person = shell({ operation: 107n });
    await agent.prepare("shared");
    await agent.send({ kind: "transactionCommit", txnId: "shared" });
    expect((await person.onAction({ controllerId: "note-controller", action: "loadExample", args: {} })).kind).toBe("applied");
    await person.arriveLate();
    expect(person.loads).toEqual(["load"]);
    await agent.arriveLate();
    expect(agent.loads).toEqual([]);
  });

  test("the preview asks the live program about the exact invocation and warns only when it replaces", async () => {
    const replacing = shell({ operation: 104n });
    expect((await replacing.prepare("warn")).warnings).toContain(LIVE_REPLACEMENT_WARNING_V1);
    expect(replacing.previews).toHaveLength(1);
    expect(replacing.previews[0]).toMatchObject({ action: { address: { pluginId: "note", appId: "note", actionId: "loadExample" } } });
    const harmless = shell({ operation: 105n, replaces: false });
    expect((await harmless.prepare("quiet")).warnings).not.toContain(LIVE_REPLACEMENT_WARNING_V1);
    expect(harmless.loads).toEqual([]);
  });
});
