/** 🧭️ The input funnel resolves a surface dispatch of a declared command to its command address once: a panel row reaches `handleCommand`, a window action stays on `handleAction`, and an undeclared id is still refused. */
import { describe, expect, it, vi } from "vitest";
import { SemioFaultError } from "@semio-tech/framework";
import { createDocumentLoadGateV1 } from "../../🧱️elements/🏛️ShellHost/⏳️document-load-gate/🟦️.ts";
import { captureWindowMountV1, reconcileWindowMountsV1 } from "../../🧱️elements/🏛️ShellHost/⌨️window-scope/mount.ts";
import { leftoverWorldSelectionOverlayV1 } from "../../🧱️elements/🌐️World3dHost/🔗️instance-selection/🟦️.ts";
import programs from "./program-lifetime.json";
import type { ShellInputActionV1 } from "../../🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import ownership from "./window-ownership.json";
import utilityCases from "../../🧱️elements/🏛️ShellHost/🎯️requested-utility/🧪️tests/🙋️author-choice/ownership.json";
import isEqual from "lodash/isEqual";
import { captureShortcutDispatchV1, inputActionWindowV1, createInputLedgerV1, createToolRegistersV1 } from "../../🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { runShellInput } from "../../🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts";
import { offerPastedMediaV1, preselectedFilesV1 } from "../../🧱️elements/🛠️ShellHelpers/🖼️media-clipboard/🟦️.ts";
import clipboardOwner from "./clipboard-owner.json";
import importCommandOwner from "./import-command-owner.json";
import { createElement } from "react";
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { encodePackValue } from "@semio-tech/framework/packs";
import { OpenWithPrompt, OpenWithPromptHostV1 } from "../../🧱️elements/🏛️ShellHost/🧭️open-with/🟦️.tsx";
import { deliverWorkspaceClipboardTurn } from "../../🧱️elements/🔌️PluginRuntime/🧵️turn-dispatch/workspace-clipboard.ts";
import { captureSystemMediaPaste, settledSystemClipboardPublication } from "../../🧱️elements/🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts";
import { mediaClipboardPortsV1, systemPasteArgsV1, takeOfferedSystemPasteV1 } from "../../🧱️elements/🛠️ShellHelpers/🖼️media-clipboard/🟦️.ts";
import clipboardChoice from "./clipboard-choice.json";

const withDefaults = <T extends object>(base: T): T => new Proxy(base, { get: (target, key) => (key in target ? (target as Record<PropertyKey, unknown>)[key] : vi.fn(() => undefined)) });
const output = { output: null, mutations: [], inverseGroup: { invocationId: "", mutations: [], inverseMutations: [] }, uiScope: { kind: "none" } };

function harness(role = "editor", naturalAsAction = false) {
  const app = {
    id: "editor",
    role,
    controllerId: "editor-controller",
    defaultModeId: "edit",
    panelTabs: [],
    modes: [{ id: "edit", commands: [{ id: "modeVerb", kind: "mutation", semantics: {} }] }],
    actions: naturalAsAction ? [{ id: "saveArtifactFile", kind: "shell", semantics: {} }, { id: "openArtifactFile", kind: "shell", semantics: {} }] : [],
    commands: [{ id: "addLayer", kind: "mutation", semantics: {} }, { id: "exportMediaFile", kind: "shell", semantics: {} }, ...(naturalAsAction ? [] : [{ id: "saveArtifactFile", kind: "shell", semantics: {} }, { id: "openArtifactFile", kind: "shell", semantics: {} }])],
    utilities: [{ id: "move", label: { en: "Move", de: "Verschieben" } }],
    tools: [{ id: "draw" }],
    windowKinds: [{ id: "main", bodyKey: "board", utilities: ["move"], actions: [{ id: "pan", kind: "view", semantics: {} }, { id: "setCamera", kind: "view", semantics: {} }] }],
  };
  const handleCommand = vi.fn(async () => output);
  const handleAction = vi.fn(async () => output);
  const applyHostEffects = vi.fn(async () => {});
  const commitSettled = vi.fn(async () => {});
  const handle = withDefaults({ pluginId: "p", handleCommand, handleAction, commitSettled });
  const session = { pluginId: "p", instanceId: 1, app, viewState: { activeModeId: "edit", activeWindowKindId: "main" } };
  const ledger = createInputLedgerV1();
  const rootRef = { current: null };
  const toolRegisters = createToolRegistersV1();
  const writeUtilityRegister = vi.fn(() => ({ kind: "applied", changed: true }));
  const writeToolRegister = vi.fn(() => ({ kind: "applied", changed: true }));
  const notices: string[] = [];
  const levels: string[] = [];
  const clipboardFragmentRef: { current: unknown } = { current: null };
  const openWithPrompts = new OpenWithPromptHostV1();
  const showTransientNoticeRef = { current: vi.fn() };
  const loadGate = createDocumentLoadGateV1();
  const activeWindowIdRef: { current: string | null } = { current: null };
  const extraWindowInstancesRef = { current: [] as { id: string; windowKindId: string }[] };
  const mountedWindowIdsRef = { current: new Set(["main", "preview"]) };
  let mounts = reconcileWindowMountsV1(new Map(), mountedWindowIdsRef.current);
  const setMounted = (ids: string[]) => {
    mountedWindowIdsRef.current = new Set(ids);
    mounts = reconcileWindowMountsV1(mounts, mountedWindowIdsRef.current);
  };
  let ownerEpoch = 0;
  let completion: unknown = { operation: 0n, revision: 0n };
  const awaitOperationSettle = vi.fn(async () => completion);
  const documentTransfer = { exportMediaFile: vi.fn(async (_target: unknown, _current: unknown, _verb: string) => {}), saveNaturalFile: vi.fn(async () => {}), openNaturalFile: vi.fn(async () => {}), exportDocumentArchive: vi.fn(async () => {}), importDocumentArchive: vi.fn(async () => {}) };
  const send = async (verb: string, commandAddress?: { owner: { app: { pluginId: string; appId: string } }; commandId: string }, origin: "agent" | "tick" | "gesture" = "agent", args: Record<string, unknown> = { id: 1 }, beforeDelivery?: () => void, targetProgram?: ShellInputActionV1["targetProgram"], beforeIssue?: () => void) => {
    const capture = captureShortcutDispatchV1(input => input, { pluginId: "p", appId: app.id, instanceId: 1, spawnedId: null }, activeWindowIdRef.current, mounts);
    beforeIssue?.();
    const action = { controllerId: "editor-controller", action: verb, args, commandAddress, targetProgram };
    const input: ShellInputActionV1 = beforeIssue ? capture(action) : action;
    const entry = ledger.issue(input, { windowId: beforeIssue ? inputActionWindowV1(input, activeWindowIdRef.current) : activeWindowIdRef.current, origin });
    const settle = (outcome: never) => { ledger.settle(outcome); return outcome; };
    const ports = withDefaults({
      requested: input, entry, session, windowIsCurrent: captureWindowMountV1(() => mounts, entry.provenance.windowId, input.shortcutWindow?.mount), writeUtilityRegister, writeToolRegister, primaryPluginId: "p", hostMode: false, panel: null,
      loadedPlugins: [{ handle, manifest: { pluginId: "p", apps: [app], commands: [] } }],
      clipboardFragmentRef, showTransientNoticeRef, activeWindowIdRef, spawnedIdsRef: { current: [] }, extraWindowInstancesRef,
      tutorialPlayingRef: { current: false }, tutorialRecordingRef: { current: false }, tutorialDrivenRef: { current: { active: false } }, tutorialRecorderRef: { current: null },
      activeToolIdRef: { current: null }, activeUtilityByWindowIdRef: { current: {} }, identityRef: { current: null }, uiLocaleRef: { current: "en" }, uiTerminologyRef: { current: undefined },
      sessionWorkRef: { current: { begin: () => () => {} } }, historyStore: { get: () => ({ entries: {} }) },
      uiLocale: "en", uiTerminology: undefined, hubIdentityGateRef: { current: undefined },
      captureDialogOrigin: () => undefined, isCurrentDialogOrigin: () => true, captureEffectOwner: () => ({ session, epoch: ownerEpoch }), isCurrentEffectOwner: (owner: { epoch: number }) => owner.epoch === ownerEpoch,
      directBrowserActorForSession: () => null, dropForSealedInstance: () => false, dropForRetiredInstance: () => false, completeIntroductionInteraction: () => {},
      applyHistoryPatch: () => {}, applyLeftoverInteractionView: () => {}, applyHostEffects, refreshHistorySnapshot: () => {}, observeLocalInteraction: () => {},
      awaitOperationSettle, refusalReasonForError: (error: unknown) => ({ reason: "dispatch-failed", detail: String(error) }),
      applied: () => settle({ kind: "applied", inputSeq: entry.provenance.inputSeq } as never),
      refuse: (reason: string, detail?: string, _notified?: boolean, diagnostic?: unknown, _draft?: unknown, level?: string) => { levels.push(level ?? "warning"); return settle({ kind: "refused", inputSeq: entry.provenance.inputSeq, reason, retryable: false, detail, diagnostic } as never); },
      core: withDefaults({ scope: { rootRef }, toolRegisters, clipboardFragmentRef, openWithPrompts, showTransientNoticeRef, uiLocaleRef: { current: "en" }, toolRegisterRef: { current: null }, focusedHistoryV1: () => ({ canUndo: false, canRedo: false }), mountedWindowIdsRef, mountedWindowOwnersRef: { get current() { return mounts; } }, treeWindowSchedulerRef: { current: { viewStateFields: () => ({}) } }, contributorInstancesRef: { current: new Map() }, documentLoadGateRef: { current: loadGate }, showTransientNotice: (text: string) => notices.push(text), documentTransferRef: { current: documentTransfer }, shellStateRef: { current: { pluginRuntime: { session } } } }),
      propagateFailure: false, lifecycle: undefined, requiredOperationOwner: undefined, submittedOrigin: undefined, onAction: async () => { throw new Error("no follow-up"); },
    });
    beforeDelivery?.();
    return runShellInput(ports as never);
  };
  return { send, rootRef, extraWindowInstancesRef, commitSettled, writeUtilityRegister, writeToolRegister, handleCommand, handleAction, applyHostEffects, awaitOperationSettle, notices, documentTransfer, loadGate, levels, activeWindowIdRef, mountedWindowIdsRef, setMounted, app, clipboardFragmentRef, openWithPrompts, replaceDocument: () => { ownerEpoch++; }, setCompletion: (value: unknown) => { completion = value; } };
}

describe("🧭️ input funnel command resolution", () => {
  it("settles a mutation command's admitted operation before reporting it applied", async () => {
    const h = harness();
    h.handleCommand.mockResolvedValueOnce({ ...output, output: { operationId: "1024", generation: "1" } } as never);
    h.setCompletion({ operation: 1024n, revision: 1n });
    expect(await h.send("addLayer")).toEqual({ kind: "applied", inputSeq: 1 });
    expect(h.awaitOperationSettle).toHaveBeenCalledOnce();
  });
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

  it("dispatches format-aware file import to the editor that owns its picker", async () => {
    const h = harness();
    const { command, effect } = importCommandOwner;
    h.app.commands.push({ id: command, kind: "shell", semantics: {} });
    h.handleCommand.mockResolvedValueOnce({ ...output, requestedEffects: [effect] } as never);
    expect((await h.send(command)).kind).toBe("applied");
    expect(h.handleCommand).toHaveBeenCalledOnce();
    expect(h.handleAction).not.toHaveBeenCalled();
    expect(h.applyHostEffects).toHaveBeenCalledWith(
      [effect], expect.anything(), expect.anything(), expect.anything(),
    );
  });

  it("performs the addressed media export in the owning shell and rejects another app", async () => {
    const { send, handleCommand, handleAction, documentTransfer } = harness();
    const address = { owner: { app: { pluginId: "p", appId: "editor" } }, commandId: "exportMediaFile" };
    expect((await send("exportMediaFile", address)).kind).toBe("applied");
    expect(documentTransfer.exportMediaFile).toHaveBeenCalledTimes(1);
    expect(documentTransfer.exportMediaFile.mock.calls[0]?.[2]).toBe("exportMediaFile");
    expect((await send("exportMediaFile", { ...address, owner: { app: { pluginId: "p", appId: "other" } } })).kind).toBe("refused");
    expect(documentTransfer.exportMediaFile).toHaveBeenCalledTimes(1);
    expect(handleCommand).not.toHaveBeenCalled();
    expect(handleAction).not.toHaveBeenCalled();
  });

  it("performs declared natural-file actions in the shell", async () => {
    const { send, handleCommand, handleAction, documentTransfer } = harness("editor", true);
    expect((await send("openArtifactFile")).kind).toBe("applied");
    expect((await send("saveArtifactFile")).kind).toBe("applied");
    expect(documentTransfer.openNaturalFile).toHaveBeenCalledTimes(1);
    expect(documentTransfer.saveNaturalFile).toHaveBeenCalledTimes(1);
    expect(handleCommand).not.toHaveBeenCalled();
    expect(handleAction).not.toHaveBeenCalled();
  });

  it("refuses a natural-file command addressed to another owner", async () => {
    const { send, documentTransfer } = harness("editor", true);
    const outcome = await send("openArtifactFile", { owner: { app: { pluginId: "other", appId: "editor" } }, commandId: "openArtifactFile" });
    expect(outcome).toMatchObject({ kind: "refused", reason: "undeclared-action" });
    expect(documentTransfer.openNaturalFile).not.toHaveBeenCalled();
  });

  it("keeps a window action on the action port", async () => {
    const { send, handleCommand, handleAction, activeWindowIdRef } = harness();
    activeWindowIdRef.current = "main";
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

const pasteOwnerCases = clipboardOwner as readonly { change: "document" | "window" | "focus" | "reopen"; expected: "refused" | "applied" }[];

for (const row of pasteOwnerCases) it(`settles a delayed Paste after a ${row.change} change`, async () => {
  const h = harness();
  h.app.commands.push({ id: "paste", kind: "mutation", semantics: {} });
  h.activeWindowIdRef.current = "main";
  let releaseRead!: (value: string) => void;
  let announceRead!: () => void;
  const readStarted = new Promise<void>(resolve => { announceRead = resolve; });
  const clipboardAnswer = new Promise<string>(resolve => { releaseRead = resolve; });
  vi.stubGlobal("navigator", {
    permissions: { query: async () => ({ state: "granted" }) },
    clipboard: { readText: () => { announceRead(); return clipboardAnswer; } },
  });
  const pending = h.send("paste");
  try {
    await Promise.race([readStarted, pending.then(result => { throw new Error("Paste settled before reading the clipboard " + JSON.stringify(result)); })]);
    if (row.change === "document") h.replaceDocument();
    if (row.change === "window" || row.change === "reopen") h.setMounted(["preview"]);
    if (row.change === "reopen") h.setMounted(["preview", "main"]);
    if (row.change === "focus") h.activeWindowIdRef.current = "preview";
    releaseRead("original clipboard");
    const result = await pending;
    if (row.expected === "refused") {
      expect(result).toMatchObject({ kind: "refused", reason: "owner-mismatch" });
      expect(h.handleCommand).not.toHaveBeenCalled();
    } else {
      expect(result.kind).toBe("applied");
      expect(h.handleCommand).toHaveBeenCalledOnce();
    }
  } finally {
    releaseRead("original clipboard");
    vi.unstubAllGlobals();
  }
});

const mediaCommands = [
  { id: "paste", kind: "mutation", semantics: {} },
  { id: "importImage", kind: "mutation", semantics: {}, args: [{ id: "clipboardMedia", schema: { options: [{ value: "image/png" }] } }, { id: "clipboardMediaBytes", schema: { max: 1024 } }] },
];

it("imports a pasted image through the app's media port instead of dispatching paste", async () => {
  const h = harness();
  h.app.commands.push(...mediaCommands);
  const file = new File([new Uint8Array(8)], "shot.png", { type: "image/png" });
  expect((await h.send("paste", undefined, "gesture", { systemMedia: offerPastedMediaV1([file]) })).kind).toBe("applied");
  expect(h.handleCommand).not.toHaveBeenCalled();
  expect(h.applyHostEffects).toHaveBeenCalledWith([{ requestFileOpen: { req: 0, accept: "image/png", readAs: "dataUrl", importAction: "importImage", multiple: false, maxFileBytes: 1024 } }], expect.anything(), undefined, expect.anything());
});

it("imports a file dropped on a window through the command that declares the drop, and only through that one", async () => {
  const h = harness();
  h.app.commands.push({ id: "importModel", kind: "mutation", semantics: {}, args: [{ id: "fileDrop", schema: { options: [{ value: ".glb" }] } }, { id: "fileDropBytes", schema: { max: 1024 } }] } as never);
  const file = new File([new Uint8Array(8)], "chair.glb");
  expect((await h.send("importModel", undefined, "gesture", { windowId: "main", droppedFile: offerPastedMediaV1([file]) })).kind).toBe("applied");
  expect(h.handleCommand).not.toHaveBeenCalled();
  expect(h.applyHostEffects).toHaveBeenCalledWith([{ requestFileOpen: { req: 0, accept: ".glb", readAs: "dataUrl", importAction: "importModel", multiple: false, maxFileBytes: 1024 } }], expect.anything(), undefined, expect.anything());
  const [effect] = (h.applyHostEffects.mock.calls as unknown as [readonly [object]][])[0]![0];
  expect(preselectedFilesV1(effect)).toEqual([file]);
  expect(await h.send("addLayer", undefined, "gesture", { droppedFile: offerPastedMediaV1([file]) })).toMatchObject({ kind: "refused", reason: "undeclared-action" });
  expect(h.applyHostEffects).toHaveBeenCalledOnce();
});

it("never reads the system clipboard of a media port app for a paste no person asked for", async () => {
  const h = harness();
  h.app.commands.push(...mediaCommands);
  const read = vi.fn(async () => []);
  vi.stubGlobal("navigator", { clipboard: { read, readText: read } });
  try {
    await h.send("paste");
    expect(read).not.toHaveBeenCalled();
    await h.send("paste", undefined, "gesture");
    expect(read).toHaveBeenCalledOnce();
  } finally {
    vi.unstubAllGlobals();
  }
});

it.each(ownership.flatMap(row => ["before issue", "after issue"].map(phase => ({ ...row, phase }))))("$name • $phase", async row => {
  const h = harness();
  h.activeWindowIdRef.current = "main";
  const change = () => {
    h.activeWindowIdRef.current = "preview";
    if (row.change !== "focus") h.setMounted(["preview"]);
    if (row.change === "remount") h.setMounted(["preview", "main"]);
  };
  const result = await h.send(row.verb, undefined, "gesture", { utilityId: "move", toolId: "draw" },
    row.phase === "after issue" ? change : undefined, undefined, row.phase === "before issue" ? change : undefined);
  expect(result.kind).toBe(row.expect);
  if (row.expect === "refused") {
    expect(h.writeUtilityRegister).not.toHaveBeenCalled();
    expect(h.handleAction).not.toHaveBeenCalled();
    return;
  }
  if (row.verb === "setActiveTool") {
    expect(leftoverWorldSelectionOverlayV1(h.rootRef, null)?.activeToolId).toBe("draw");
    expect(h.writeToolRegister).toHaveBeenCalledOnce();
    expect(h.writeToolRegister).toHaveBeenCalledWith("draw", null, expect.anything());
    if (!row.window) {
      expect(h.handleAction).not.toHaveBeenCalled();
      return;
    }
  }
  const handler = row.verb === "addLayer" ? h.handleCommand : h.handleAction;
  expect(handler).toHaveBeenCalledOnce();
  const view = (handler.mock.calls[0] as unknown as [number, unknown, { windowId?: string; focusedWindowId?: string }])[2];
  expect(isEqual(view.windowId, row.window)).toBe(true);
  if (!row.window) expect(view.focusedWindowId).toBeUndefined();
  if (row.verb === "setActiveUtility") expect(h.writeUtilityRegister.mock.calls[0]?.at(0)).toBe(row.window);
});

it("never arms a utility on a replacement pane while a previous edit settles", async () => {
  const h = harness();
  h.activeWindowIdRef.current = "main";
  h.commitSettled.mockImplementationOnce(async () => {
    h.setMounted([]);
    h.setMounted(["main"]);
  });
  const result = await h.send("setActiveUtility", undefined, "gesture", { utilityId: "move" });
  expect(result.kind).toBe("refused");
  expect(h.writeUtilityRegister).not.toHaveBeenCalled();
  expect(h.handleAction).not.toHaveBeenCalled();
});

it.each(utilityCases)("dispatches the issued utility owner when focus moves ($owner to $focus)", async row => {
  const h = harness();
  h.extraWindowInstancesRef.current = ["plan", "world"].map(id => ({ id, windowKindId: "main" }));
  h.setMounted(["plan", "world"]);
  h.activeWindowIdRef.current = row.owner;
  const result = await h.send("setActiveUtility", undefined, "gesture", { utilityId: "move", windowId: row.argument }, () => {
    h.activeWindowIdRef.current = row.focus;
  });
  expect(result.kind).toBe(row.expected ? "applied" : "refused");
  expect(h.writeUtilityRegister.mock.calls.map(call => call.at(0))).toEqual(row.expected ? [row.expected] : []);
  if (row.expected) expect(h.handleAction.mock.calls[0]?.at(2)).toMatchObject({ windowId: row.expected });
  else expect(h.handleAction).not.toHaveBeenCalled();
});

it.each(programs)("keeps commands on their original app instance • $name", async ({ name, expected, ...owner }) => {
  const h = harness();
  const address = { owner: { app: { pluginId: "p", appId: "editor" } }, commandId: "addLayer" };
  const result = await h.send("addLayer", address, "gesture", {}, undefined, owner);
  expect(result.kind, name).toBe(expected);
  if (expected === "refused") expect(result).toMatchObject({ reason: "owner-mismatch" });
  expect(h.handleCommand).toHaveBeenCalledTimes(Number(expected === "applied"));
  expect(h.handleAction).not.toHaveBeenCalled();
});


for(const row of clipboardChoice.cases) it("routes an ambiguous native paste after denied Cut: "+row.name,async()=>{
 const h=harness();h.app.commands.push(...mediaCommands,{id:"cut",kind:"mutation",semantics:{}});h.activeWindowIdRef.current="main";
 const read=vi.fn(async()=>[]),readText=vi.fn(async()=>"unexpected"),writeText=vi.fn(async()=>{throw new DOMException("denied","NotAllowedError");});
 vi.stubGlobal("navigator",{clipboard:{read,readText,writeText},permissions:{query:async()=>({state:"granted"})}});
 vi.stubGlobal("ResizeObserver",class{observe(){} unobserve(){} disconnect(){}});
 const view=render(createElement(OpenWithPrompt,{host:h.openWithPrompts,locale:"en"}));
 try{
  h.handleCommand.mockImplementationOnce(async()=>{deliverWorkspaceClipboardTurn("p#1",{effects:[{tag:"clipboard-write",val:{fragment:encodePackValue(clipboardChoice.fragment)}}],uiPatches:[],status:{tag:"idle"},nextWake:null} as never);return output;});
  expect((await h.send("cut",undefined,"gesture",{})).kind).toBe("applied");
  expect(await settledSystemClipboardPublication()).toBe(false);expect(writeText).toHaveBeenCalledOnce();expect(h.clipboardFragmentRef.current).toEqual(clipboardChoice.fragment);
  h.handleCommand.mockClear();
  const png=new File([new Uint8Array(clipboardChoice.png)],"external.png",{type:"image/png"}),target=document.createElement("div"),capture=captureSystemMediaPaste(target,true);
  const event=new Event("paste",{bubbles:true,cancelable:true});Object.defineProperty(event,"clipboardData",{value:{items:row.payload==="text"?[]:[{kind:"file",getAsFile:()=>png}],getData:(type:string)=>type==="text/plain"&&row.payload?"external clipboard":""}});target.dispatchEvent(event);
  const captured=await capture();expect(event.defaultPrevented).toBe(true);expect(captured.needsSourceChoice).toBe(true);
  const args=systemPasteArgsV1(mediaClipboardPortsV1(h.app),captured),token=args.systemMedia;
  expect(args).toEqual({systemPasteChoice:true,systemMedia:expect.any(Number)});
  let pending!:ReturnType<typeof h.send>;act(()=>{pending=h.send("paste",undefined,"gesture",args);});
  await vi.waitFor(()=>expect(h.openWithPrompts.snapshot()).not.toBeNull());
  if(row.choice==="stale"||row.choice==="auto-stale")h.replaceDocument();
  if(row.choice==="window"||row.choice==="remount")h.setMounted(["preview"]);
  if(row.choice==="remount")h.setMounted(["preview","main"]);
  if(row.choice==="focus")h.activeWindowIdRef.current="preview";
  if(row.choice==="auto-stale")await vi.waitFor(()=>expect(h.openWithPrompts.snapshot()).toBeNull());
  else if(row.choice==="cancel")fireEvent.click(view.getByRole("button",{name:"Cancel"}));
  else{if(row.choice!=="retained")fireEvent.click(view.getByRole("radio",{name:"System clipboard"}));fireEvent.click(view.getByRole("button",{name:"Paste"}));}
  const result=await pending;expect(result.kind).toBe(row.outcome);
  if(row.outcome==="refused")expect(result).toMatchObject({reason:"owner-mismatch"});
  const imports=(h.applyHostEffects.mock.calls as unknown as [readonly {requestFileOpen?:{importAction?:string}}[]][]).filter(([effects])=>effects.some(effect=>effect.requestFileOpen?.importAction==="importImage"));
  expect(h.handleCommand).toHaveBeenCalledTimes(row.paste);expect(imports).toHaveLength(row.imports);
  if(row.paste){const invocation=JSON.parse((h.handleCommand.mock.calls[0] as unknown as [number,string])[1]);if(row.choice==="retained")expect(invocation.arguments.fragment).toEqual(clipboardChoice.fragment);else expect(invocation.arguments.fragment).toMatchObject({dslText:"external clipboard",sourceApp:"system-clipboard"});expect(invocation.arguments).not.toHaveProperty("systemMedia");}
  if(row.imports){expect(preselectedFilesV1(imports[0]![0][0]!)).toEqual([png]);}
  expect(takeOfferedSystemPasteV1(token)).toBeUndefined();expect(read).not.toHaveBeenCalled();expect(readText).not.toHaveBeenCalled();
 }finally{h.openWithPrompts.dispose();cleanup();vi.unstubAllGlobals();}
});
