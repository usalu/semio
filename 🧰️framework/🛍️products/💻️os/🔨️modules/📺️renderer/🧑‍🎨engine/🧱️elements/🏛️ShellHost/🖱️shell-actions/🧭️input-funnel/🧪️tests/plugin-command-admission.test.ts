import { EXPORT_PLAYBACK_FILE_ACTION_ID } from "@semio-tech/framework";
import { expect, it, vi } from "vitest";
import { type PanelDock, type PanelTabLeaf } from "@semio-tech/ui-react";
import { createToolRegistersV1 } from "../../../🎯️input-ledger/🟦️.ts";
import { createDocumentLoadGateV1 } from "../../../⏳️document-load-gate/🟦️.ts";
import { captureWindowMountV1, createWindowMountRegistryV1 } from "../../../⌨️window-scope/mount.ts";
import { StagedActionHost } from "../../../📝️staging/session.ts";
import { focusedProgramKeyV1, programHistoryKeyV1 } from "../../../🪟️spawned-program/🟦️.ts";
import { EMPTY_SHELL_HISTORY_PROJECTION_V1 } from "../../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { panelTabLocationV1 } from "../../../🔎️app-find/🟦️.ts";
import { runShellInput } from "../🟦️.ts";
import fixture from "./plugin-command-admission.json";
import windowFixture from "./window-command-collision.json";
import stagedWindow from "./staged-window-mount.json";
import stagedOwner from "./staged-owner-custody.json";
import undoFixture from "./undo-command-owner.json";
import findFixture from "./app-find-ownership.json";

vi.mock("../🚀️program-dispatch/🟦️.ts", async () => {
  const { invokeProgramInputV1 } = await import("../../../📨️program-invocation/🟦️.ts");
  return {
    dispatchDirectBrowserActorAction: async () => undefined,
    dispatchProgramAction: async ({ action, targetSession, dispatchViewState, plugin, applied }: {
      action: Parameters<typeof invokeProgramInputV1>[2];
      targetSession: { instanceId: number };
      dispatchViewState: unknown;
      plugin: Parameters<typeof invokeProgramInputV1<unknown, unknown, null>>[0];
      applied: () => unknown;
    }) => {
      await invokeProgramInputV1(plugin, targetSession.instanceId, action, () => "", dispatchViewState, null);
      return applied();
    },
  };
});

it.each(windowFixture.cases)("$windowKind pane sends a shared verb through the $route port", async row => {
  const command = { id: windowFixture.actionId, kind: "view", args: [] };
  const app = {
    id: fixture.appId, controllerId: "catalogue.editor", role: "editor", defaultModeId: fixture.activeModeId,
    modes: [{ id: fixture.activeModeId }], commands: [command],
    windowKinds: windowFixture.windowKinds.map(id => ({ id, bodyKey: id, actions: id === "canvas" ? [command] : [] })),
  };
  const windowId = row.windowKind === null ? null : row.windowKind + "-instance";
  const session = { pluginId: fixture.pluginId, instanceId: 7, app, viewState: { activeModeId: fixture.activeModeId } };
  const commandAddress = row.explicitCommand ? { owner: { app: { pluginId: fixture.pluginId, appId: app.id } }, commandId: command.id } : undefined;
  const handleCommand = vi.fn(async () => ({}));
  const handleAction = vi.fn(async () => ({}));
  const handle = { pluginId: fixture.pluginId, handleAction, handleCommand };
  const ref = <T>(current: T) => ({ current });
  const mountedWindowOwnersRef = createWindowMountRegistryV1();
  if (windowId !== null) mountedWindowOwnersRef.reconcile(new Set([windowId]));
  const outcome = await runShellInput({
    session, hostMode: false, loadedPlugins: [{ handle, manifest: { apps: [app] } }],
    requested: { controllerId: app.controllerId, action: command.id, commandAddress },
    entry: { provenance: { origin: "agent", inputSeq: 13, windowId } },
    extraWindowInstancesRef: ref(windowId ? [{ id: windowId, windowKindId: row.windowKind }] : []), spawnedIdsRef: ref([]),
    activeWindowIdRef: ref(windowId), activeUtilityByWindowIdRef: ref({}), identityRef: ref(null),
    uiLocale: "en", uiLocaleRef: ref("en"), uiTerminology: "native",
    captureDialogOrigin: () => ({}), captureEffectOwner: () => ({}), completeIntroductionInteraction: () => {},
    isCurrentDialogOrigin: () => true, isCurrentEffectOwner: () => true, windowIsCurrent: () => true,
    directBrowserActorForSession: () => null, dropForSealedInstance: () => false,
    tutorialPlayingRef: ref(false), tutorialRecordingRef: ref(false),
    core: {
      toolRegisters: createToolRegistersV1(), contributorInstancesRef: ref(new Map()), mountedWindowIdsRef: ref(new Set(windowId ? [windowId] : [])), mountedWindowOwnersRef,
      documentLoadGateRef: ref(createDocumentLoadGateV1()), shellStateRef: ref({ pluginRuntime: { session } }),
    },
    applied: () => ({ kind: "applied", inputSeq: 13 }),
    refuse: (reason: string) => ({ kind: "refused", inputSeq: 13, reason }),
  } as unknown as Parameters<typeof runShellInput>[0]);
  if (row.route === "refused") expect(outcome).toMatchObject({ kind: "refused", reason: windowId ? "undeclared-action" : "view-state-unresolved" });
  else expect(outcome.kind).toBe("applied");
  expect(handleAction).toHaveBeenCalledTimes(row.route === "action" ? 1 : 0);
  expect(handleCommand).toHaveBeenCalledTimes(row.route === "command" ? 1 : 0);
});

it.each(stagedOwner.cases)("$id", async row => {
  const { actionId, windowId, windowKind } = stagedWindow;
  const command = { id: actionId, kind: "view", args: [], staging: { bodyKey: "stage-inspect", revisionPolicy: "fixed" } };
  const app = {
    id: fixture.appId, controllerId: "catalogue.editor", role: "editor", defaultModeId: fixture.activeModeId,
    modes: [{ id: fixture.activeModeId }], windowKinds: [{ id: windowKind, bodyKey: windowKind, actions: [command] }],
  };
  const session = { pluginId: fixture.pluginId, instanceId: 7, app, viewState: { activeModeId: fixture.activeModeId } };
  const ref = <T>(current: T) => ({ current });
  const stagedActions = new StagedActionHost();
  const mountedWindowIdsRef = ref(new Set([windowId]));
  const mountedWindowOwnersRef = createWindowMountRegistryV1();
  mountedWindowOwnersRef.reconcile(mountedWindowIdsRef.current);
  const windowIsCurrent = captureWindowMountV1(() => mountedWindowOwnersRef.current, windowId);
  const sourceOwner = { active: row.active, identity: { pluginId: row.plugin === "same" ? session.pluginId : row.plugin, appId: row.app === "same" ? app.id : row.app, sessionInstanceId: row.instance } };
  const revision = "a".repeat(64);
  const revisionSource = { read: () => ({ documentRevision: revision }), subscribe: () => () => {} };
  const publication = Promise.withResolvers<{ forms: { key: string }[] }>();
  const queried = Promise.withResolvers<void>();
  const leaseAbort = new AbortController();
  let querySignal: AbortSignal | undefined;
  const handle = {
    pluginId: fixture.pluginId, handleAction: vi.fn(),
    refreshUi: vi.fn(async (_instance: number, _request: unknown, options: { signal: AbortSignal }) => {
      querySignal = options.signal;
      queried.resolve();
      return publication.promise;
    }),
    acquireOwnedUiSurface: () => ({
      signal: leaseAbort.signal, current: () => true,
      source: { view: { revision: 0, root: null, hash: null }, subscribeView: () => () => {} },
      close: async () => { leaseAbort.abort(); },
    }),
  };
  const presentations: boolean[] = [];
  stagedActions.subscribe(() => presentations.push(stagedActions.snapshot()?.controls != null));
  const pending = runShellInput({
    session, hostMode: false, loadedPlugins: [{ handle, manifest: { apps: [app] } }],
    requested: { controllerId: app.controllerId, action: actionId },
    entry: { provenance: { origin: "agent", inputSeq: 13, windowId } },
    extraWindowInstancesRef: ref([{ id: windowId, windowKindId: windowKind }]), spawnedIdsRef: ref([]),
    activeWindowIdRef: ref(windowId), activeUtilityByWindowIdRef: ref({}), identityRef: ref(null),
    uiLocale: "en", uiLocaleRef: ref("en"), uiTerminology: "native",
    captureDialogOrigin: () => ({}), captureEffectOwner: () => ({}), completeIntroductionInteraction: () => {},
    isCurrentDialogOrigin: () => true, isCurrentEffectOwner: () => true, windowIsCurrent,
    directBrowserActorForSession: () => null, dropForSealedInstance: () => false,
    tutorialPlayingRef: ref(false), tutorialRecordingRef: ref(false),
    core: {
      toolRegisters: createToolRegistersV1(), contributorInstancesRef: ref(new Map()), mountedWindowIdsRef, mountedWindowOwnersRef,
      documentLoadGateRef: ref(createDocumentLoadGateV1()), shellStateRef: ref({ pluginRuntime: { session } }),
      stagedActions, localSourceOwnerRef: ref(sourceOwner), localSourceRevisions: { acquire: () => revisionSource },
    },
    applied: () => ({ kind: "applied", inputSeq: 13 }),
    refuse: (reason: string) => ({ kind: "refused", inputSeq: 13, reason }),
  } as unknown as Parameters<typeof runShellInput>[0]);
  void pending.catch(queried.reject);
  try {
    if (!row.admitted) {
      expect(await pending).toMatchObject({ kind: "refused", reason: "owner-mismatch" });
      expect(handle.refreshUi).not.toHaveBeenCalled();
      expect(handle.handleAction).not.toHaveBeenCalled();
      return;
    }
    for (const event of stagedWindow.events) {
      if (event === "open") await queried.promise;
      if (event === "retire" || event === "remount") {
        mountedWindowIdsRef.current = new Set(event === "remount" ? [windowId] : []);
        mountedWindowOwnersRef.reconcile(mountedWindowIdsRef.current);
      }
      if (event === "deliver") publication.resolve({ forms: [{ key: "framework.staging." + windowId }] });
      await Promise.resolve();
    }
    expect(await Promise.race([pending, new Promise(resolve => setTimeout(() => resolve("pending"), 100))]))
      .toMatchObject({ kind: "refused", reason: stagedWindow.expectedOutcome });
    expect(querySignal?.aborted).toBe(true);
    expect(presentations.includes(true)).toBe(stagedWindow.expectedPublishedControls);
    expect(handle.handleAction).not.toHaveBeenCalled();
  } finally {
    await stagedActions.close();
    await pending.catch(() => {});
  }
});

it.each(undoFixture.cases)("$id", async ({ source, focused, remote, route }) => {
  const command = { id: "undo", kind: "history", args: [] };
  const app = {
    id: fixture.appId, controllerId: "catalogue.editor", role: "editor", defaultModeId: fixture.activeModeId,
    modes: [{ id: fixture.activeModeId }], windowKinds: [{ id: "main" }], commands: [command],
  };
  const session = { pluginId: fixture.pluginId, instanceId: undoFixture.sourceInstance, app, viewState: { activeModeId: fixture.activeModeId } };
  const sibling = { ...session, instanceId: undoFixture.focusedInstance };
  const sourceKey = programHistoryKeyV1(session);
  const siblingKey = programHistoryKeyV1(sibling);
  const historyStore = {
    get: () => ({
      [sourceKey]: { ...EMPTY_SHELL_HISTORY_PROJECTION_V1, canUndo: source.canUndo },
      [siblingKey]: { ...EMPTY_SHELL_HISTORY_PROJECTION_V1, canUndo: focused.canUndo },
    }),
  };
  const handleCommand = vi.fn(async () => ({}));
  const handle = { pluginId: session.pluginId, handleCommand, handleAction: vi.fn() };
  const commandAddress = { owner: { app: { pluginId: session.pluginId, appId: app.id } }, commandId: command.id };
  const ref = <T>(current: T) => ({ current });
  const outcome = await runShellInput({
    session, hostMode: false, loadedPlugins: [{ handle, manifest: { apps: [app] } }],
    requested: { controllerId: app.controllerId, action: command.id, commandAddress },
    entry: { provenance: { origin: "agent", inputSeq: 13, windowId: null } },
    extraWindowInstancesRef: ref([]), spawnedIdsRef: ref([]), activeWindowIdRef: ref(null),
    activeUtilityByWindowIdRef: ref({}), identityRef: ref(null), uiLocale: "en", uiLocaleRef: ref("en"), uiTerminology: "native",
    captureDialogOrigin: () => ({}), captureEffectOwner: () => ({}),
    isCurrentDialogOrigin: () => true, isCurrentEffectOwner: () => true, windowIsCurrent: () => true,
    directBrowserActorForSession: () => null, dropForSealedInstance: () => false,
    historyStore, showTransientNoticeRef: ref(vi.fn()),
    inferenceHistoryByRuntimeKeyRef: ref({ document: { clientInstanceId: "editor", sessionInstanceId: session.instanceId, order: remote.order, status: remote } }),
    openDocumentSessionsRef: ref(new Map([["document", { session, clientInstanceId: "editor" }]])),
    verifiedSessionAuthorityRef: ref(null),
    core: {
      toolRegisters: createToolRegistersV1(), contributorInstancesRef: ref(new Map()), mountedWindowIdsRef: ref(new Set()),
      documentLoadGateRef: ref(createDocumentLoadGateV1()), sessionWorkRef: ref({ pending: () => 0 }),
      historyOrderByProgramRef: ref(new Map([[sourceKey, source.order], [siblingKey, focused.order]])),
      focusedHistoryV1: () => historyStore.get()[siblingKey],
    },
    applied: () => ({ kind: "applied", inputSeq: 13 }),
    refuse: (reason: string, detail?: string) => ({ kind: "refused", inputSeq: 13, reason, detail }),
  } as unknown as Parameters<typeof runShellInput>[0]);
  if (route === "blocked") {
    expect(outcome).toMatchObject({ kind: "refused", reason: "dispatch-failed", detail: "undo route blocked: nothing to undo" });
    expect(handleCommand).not.toHaveBeenCalled();
  } else {
    expect(outcome.kind).toBe("applied");
    expect(handleCommand).toHaveBeenCalledWith(session.instanceId, JSON.stringify({ address: commandAddress, arguments: {} }), expect.anything(), null);
  }
});

it.each(findFixture.cases)("$name", async row => {
  const { toolId, windowKindId, inputIdPrefix } = findFixture;
  const args = { toolId, windowKindId, inputIdPrefix };
  const command = { id: "openAppFind", kind: "view", args: [] };
  const input = { controllerId: "catalogue.editor", action: command.id, args };
  const app = {
    id: fixture.appId, controllerId: input.controllerId, role: "editor", defaultModeId: fixture.activeModeId,
    modes: [{ id: fixture.activeModeId, tools: [toolId] }], tools: [{ id: toolId }],
    windowKinds: [{ id: windowKindId, bodyKey: windowKindId }, { id: "other", bodyKey: "other" }],
    commands: row.command ? [command] : [], keybindings: [{ keys: "mod+f", action: input }],
  };
  const session = { pluginId: fixture.pluginId, instanceId: 7, app, viewState: { activeModeId: fixture.activeModeId } };
  const root = document.createElement("main");
  document.body.append(root);
  const fields = new Map<string, HTMLInputElement>();
  const windows = [...findFixture.windows, "editor"];
  for (const id of windows) {
    const pane = document.createElement("div");
    pane.dataset.slot = "window";
    pane.id = id;
    const search = document.createElement("div");
    search.dataset.slot = "search";
    search.dataset.active = "true";
    const field = document.createElement("input");
    field.dataset.slot = "input";
    field.id = inputIdPrefix + id;
    search.append(field);
    pane.append(search);
    root.append(pane);
    fields.set(id, field);
  }
  const handleAction = vi.fn(async () => ({ requestedEffects: [] }));
  const handleCommand = vi.fn(async () => ({}));
  const handle = { pluginId: session.pluginId, handleAction, handleCommand };
  const ref = <T>(current: T) => ({ current });
  const registers = createToolRegistersV1();
  const key = focusedProgramKeyV1({ pluginId: session.pluginId, appId: app.id, instanceId: session.instanceId, spawnedId: null });
  const cell = registers.forApp(key);
  if (row.armed) cell.write(toolId, cell.read().generation);
  try {
    const outcome = await runShellInput({
      session, hostMode: false, loadedPlugins: [{ handle, manifest: { apps: [app] } }], requested: input,
      entry: { provenance: { origin: "agent", inputSeq: 13, windowId: row.requested } },
      extraWindowInstancesRef: ref(windows.map(id => ({ id, windowKindId: id === "editor" ? "other" : windowKindId }))),
      spawnedIdsRef: ref([]), activeWindowIdRef: ref(row.requested), activeUtilityByWindowIdRef: ref({}), identityRef: ref(null),
      uiLocale: "en", uiLocaleRef: ref("en"), uiTerminology: "native", uiTerminologyRef: ref("native"),
      captureDialogOrigin: () => ({}), captureEffectOwner: () => ({}), completeIntroductionInteraction: () => {},
      isCurrentDialogOrigin: () => true, isCurrentEffectOwner: () => true, windowIsCurrent: () => row.mounted,
      directBrowserActorForSession: () => null, dropForSealedInstance: () => false,
      applyHistoryPatch: () => {}, applyLeftoverInteractionView: () => {}, applyHostEffects: async () => {},
      writeToolRegister: cell.write, tutorialPlayingRef: ref(false), tutorialRecordingRef: ref(false),
      core: {
        scope: { rootRef: ref(root) }, toolRegisters: registers, toolRegisterRef: ref(cell), contributorInstancesRef: ref(new Map()),
        mountedWindowIdsRef: ref(new Set(windows.filter(id => id !== row.requested || row.mounted))), mountedWindowOwnersRef: ref(new Map(windows.filter(id => id !== row.requested || row.mounted).map(id => [id, Symbol(id)]))),
        documentLoadGateRef: ref(createDocumentLoadGateV1()),
      },
      applied: () => ({ kind: "applied", inputSeq: 13 }),
      refuse: (reason: string) => ({ kind: "refused", inputSeq: 13, reason }),
    } as unknown as Parameters<typeof runShellInput>[0]);
    if (row.expect === "command") {
      expect(outcome.kind).toBe("applied");
      expect(handleCommand).toHaveBeenCalledOnce();
    } else if (row.expect === "applied") {
      expect(outcome.kind).toBe("applied");
      expect(document.activeElement).toBe(fields.get(row.requested));
      expect(cell.read().value).toBe(toolId);
      expect(handleAction).toHaveBeenCalledTimes(row.armed ? 0 : 1);
    } else {
      expect(outcome).toMatchObject({ kind: "refused", reason: row.expect });
      expect(cell.read().value).toBe(null);
      expect(handleAction).not.toHaveBeenCalled();
    }
    if (row.expect !== "applied") expect(root.contains(document.activeElement)).toBe(false);
  } finally { root.remove(); }
});

it.each(findFixture.panelCases.flatMap(row => ["openAppFind", "setActivePanelTab"].map(action => ({ ...row, action }))))(
  "$action opens the live panel for $expect", async ({ mobile, shell, anchor, path, action, expect: fieldId }) => {
  const { panelTabId, fieldKey } = findFixture.panel;
  const input = { controllerId: "catalogue.editor", action: "openAppFind", args: findFixture.panel };
  const app = {
    id: fixture.appId, controllerId: input.controllerId, role: "editor", defaultModeId: fixture.activeModeId,
    modes: [{ id: fixture.activeModeId }], windowKinds: [{ id: "main" }],
    keybindings: [{ keys: "mod+f", action: input }],
    panelTabs: [{ kind: { kind: "app", id: panelTabId }, group: "workbench", children: [] }],
  };
  const session = { pluginId: fixture.pluginId, instanceId: 7, app, viewState: { activeModeId: fixture.activeModeId } };
  const root = document.createElement("main");
  root.dataset.shellId = shell;
  const nested = document.createElement("section");
  nested.dataset.shellId = "nested";
  root.append(nested);
  for (const { shell: owner, anchor, tab, field: id } of findFixture.panelRouting) {
    const field = document.createElement("input");
    field.id = id;
    field.dataset.uiNodeKey = fieldKey;
    const element = document.createElement("div");
    element.dataset.slot = "panel";
    element.dataset.anchor = anchor;
    element.dataset.panelVisible = "true";
    element.dataset.activeTabId = tab;
    if (anchor === "mobile") element.dataset.panel = "mobilePanel";
    element.append(field);
    (owner === shell ? root : nested).append(element);
  }
  document.body.append(root);
  const ref = <T>(current: T) => ({ current });
  const dispatch = vi.fn();
  const tab: PanelTabLeaf = { kind: "leaf", id: panelTabId, icon: () => null, name: "Find", trees: [] };
  const dock: PanelDock = { anchors: {
    "top-left": [], "top-middle": [], "top-right": [], "right-middle": [],
    "bottom-right": [], "bottom-middle": [], "bottom-left": [],
    "left-middle": [{ kind: "branch", id: "user-branch", icon: () => null, name: "Moved", children: [tab] }],
  } };
  try {
    const outcome = await runShellInput({
      session, hostMode: false, loadedPlugins: [], requested: action === "openAppFind" ? input : { ...input, action, args: { tabId: panelTabId } }, dispatch, mobile,
      entry: { provenance: { origin: "agent", inputSeq: 13, windowId: null } },
      extraWindowInstancesRef: ref([]), spawnedIdsRef: ref([]), activeWindowIdRef: ref(null),
      tutorialPlayingRef: ref(false), tutorialRecordingRef: ref(false), completeIntroductionInteraction: vi.fn(),
      captureDialogOrigin: () => ({}), captureEffectOwner: () => ({}),
      isCurrentDialogOrigin: () => true, isCurrentEffectOwner: () => true,
      core: {
        scope: { rootRef: ref(root) }, toolRegisters: createToolRegistersV1(), contributorInstancesRef: ref(new Map()),
        resolvePanelTabLocation: (_: unknown, id: string) => panelTabLocationV1(dock, mobile ? [tab] : null, id),
      },
      applied: () => ({ kind: "applied", inputSeq: 13 }),
      refuse: (reason: string) => ({ kind: "refused", inputSeq: 13, reason }),
    } as unknown as Parameters<typeof runShellInput>[0]);
    expect(outcome.kind).toBe("applied");
    expect(dispatch).toHaveBeenCalledWith(mobile ? { type: "SET_MOBILE_PANEL_PATH", value: path } : { type: "SET_PANEL_PATH", anchor, value: path });
    if (action === "openAppFind") expect(document.activeElement?.id).toBe(fieldId);
    else expect(document.activeElement).toBe(document.body);
  } finally { root.remove(); }
});

it.each(fixture.cases)("$owner command $commandId returns $expect without panes", async row => {
  const command = { id: row.commandId ?? fixture.commandId, kind: "view", args: [] };
  const app = {
    id: fixture.appId, controllerId: "catalogue.editor", role: "editor", defaultModeId: fixture.activeModeId,
    modes: [{ id: fixture.activeModeId, commands: row.declared && row.owner === "mode" ? [command] : [] }, { id: "browse", commands: [] }],
    windowKinds: [{ id: "main" }],
    commands: row.declared && row.owner === "app" ? [command] : [],
  };
  const session = { pluginId: fixture.pluginId, instanceId: row.retired ? 8 : 7, app, viewState: { activeModeId: row.inactiveMode ? "browse" : fixture.activeModeId } };
  const pluginId = row.foreign ? "another-plugin" : fixture.pluginId;
  const owner = row.owner === "plugin" ? { plugin: { pluginId } }
    : row.owner === "mode" ? { mode: { pluginId, appId: app.id, modeId: fixture.activeModeId } }
    : { app: { pluginId, appId: row.foreignApp ? "another-app" : app.id } };
  const commandAddress = { owner, commandId: command.id };
  const targetProgram = row.retired ? { pluginId: fixture.pluginId, appId: app.id, instanceId: 7, spawnedId: null } : undefined;
  const handleCommand = vi.fn(async () => ({}));
  const handleAction = vi.fn(async () => ({}));
  const handle = { pluginId: fixture.pluginId, handleAction, handleCommand };
  const manifest = { commands: row.declared && row.owner === "plugin" ? [command] : [], apps: [app] };
  const ref = <T>(current: T) => ({ current });
  const documentLoad = createDocumentLoadGateV1();
  const release = row.switchWhileLoading ? documentLoad.begin(session.pluginId, session.instanceId) : undefined;
  const shellStateRef = ref({ pluginRuntime: { session } });
  const transfer = { exportDocumentArchive: vi.fn(), saveNaturalFile: vi.fn() };
  const focusedHistory = vi.fn(() => ({ canUndo: false }));
  const pending = runShellInput({
    session, hostMode: false, loadedPlugins: [{ handle, manifest }],
    requested: { controllerId: app.controllerId, action: command.id, commandAddress, targetProgram },
    entry: { provenance: { origin: "agent", inputSeq: 13, windowId: null } },
    extraWindowInstancesRef: ref([]), spawnedIdsRef: ref([]), activeWindowIdRef: ref(null),
    activeUtilityByWindowIdRef: ref({}), identityRef: ref(null), uiLocale: "en", uiLocaleRef: ref("en"), uiTerminology: "native",
    captureDialogOrigin: () => ({}), captureEffectOwner: () => ({}),
    isCurrentDialogOrigin: () => true, isCurrentEffectOwner: () => true, windowIsCurrent: () => true,
    directBrowserActorForSession: () => null, dropForSealedInstance: () => false,
    historyStore: { get: () => ({}) }, inferenceHistoryByRuntimeKeyRef: ref(new Map()),
    openDocumentSessionsRef: ref(new Map()), showTransientNoticeRef: ref(vi.fn()),
    core: {
      toolRegisters: createToolRegistersV1(), contributorInstancesRef: ref(new Map()), mountedWindowIdsRef: ref(new Set()),
      documentLoadGateRef: ref(documentLoad), documentTransferRef: ref(transfer), shellStateRef,
      sessionWorkRef: ref({ pending: () => 0 }), focusedHistoryV1: focusedHistory,
    },
    applied: () => ({ kind: "applied", inputSeq: 13 }),
    refuse: (reason: string) => ({ kind: "refused", inputSeq: 13, reason }),
  } as unknown as Parameters<typeof runShellInput>[0]);
  if (release) {
    expect(documentLoad.deferred(session.pluginId, session.instanceId)).toBe(1);
    shellStateRef.current.pluginRuntime.session = { ...session, viewState: { activeModeId: "browse" } };
    release();
  }
  const outcome = await pending;
  if (row.expect === "applied") {
    expect(outcome.kind).toBe("applied");
    expect(handleCommand).toHaveBeenCalledWith(7, JSON.stringify({ address: commandAddress, arguments: {} }), expect.objectContaining({ windowInstances: [] }), null);
  } else {
    expect(outcome).toMatchObject({ kind: "refused", reason: row.expect });
    expect(handleCommand).not.toHaveBeenCalled();
  }
  expect(handleAction).not.toHaveBeenCalled();
  expect(transfer.exportDocumentArchive).not.toHaveBeenCalled();
  expect(transfer.saveNaturalFile).not.toHaveBeenCalled();
  expect(focusedHistory).not.toHaveBeenCalled();
});


it.each(fixture.transfers)("$commandId keeps its source when focus moves", async row => {
  const command = { id: row.commandId, kind: "view", args: [] };
  const app = { id: fixture.appId, controllerId: "catalogue.editor", role: "editor", defaultModeId: fixture.activeModeId, modes: [{ id: fixture.activeModeId }], windowKinds: [], commands: [command] };
  const session = { pluginId: fixture.pluginId, instanceId: row.sourceInstance, app, viewState: { activeModeId: fixture.activeModeId } };
  const sibling = { ...session, instanceId: row.focusedInstance, app: { ...app, id: row.focusedAppId } };
  const handle = { pluginId: fixture.pluginId, handleCommand: vi.fn(), handleAction: vi.fn() };
  const ref = <T>(current: T) => ({ current });
  const transfer = { exportDocumentArchive: vi.fn(), importDocumentArchive: vi.fn(), saveNaturalFile: vi.fn(), openNaturalFile: vi.fn() };
  const outcome = await runShellInput({
    session, hostMode: false, loadedPlugins: [{ handle, manifest: { apps: [app] } }],
    requested: { controllerId: app.controllerId, action: command.id, commandAddress: { owner: { app: { pluginId: fixture.pluginId, appId: app.id } }, commandId: command.id } },
    entry: { provenance: { origin: "agent", inputSeq: 13, windowId: null } },
    extraWindowInstancesRef: ref([]), spawnedIdsRef: ref([]), activeWindowIdRef: ref(null), activeUtilityByWindowIdRef: ref({}), identityRef: ref(null), uiLocale: "en", uiLocaleRef: ref("en"), uiTerminology: "native",
    captureDialogOrigin: () => ({}), captureEffectOwner: () => ({}), isCurrentDialogOrigin: () => true, isCurrentEffectOwner: () => true, windowIsCurrent: () => true,
    directBrowserActorForSession: () => null, dropForSealedInstance: () => false, showTransientNoticeRef: ref(vi.fn()),
    core: { toolRegisters: createToolRegistersV1(), contributorInstancesRef: ref(new Map()), mountedWindowIdsRef: ref(new Set()), documentLoadGateRef: ref(createDocumentLoadGateV1()), documentTransferRef: ref(transfer), shellStateRef: ref({ pluginRuntime: { session: sibling } }) },
    applied: () => ({ kind: "applied" }), refuse: (reason: string) => ({ kind: "refused", reason }),
  } as unknown as Parameters<typeof runShellInput>[0]);
  expect(outcome.kind).toBe("applied");
  const call = transfer[row.method as keyof typeof transfer].mock.calls[0] as unknown[];
  const owned = row.method === "openNaturalFile" ? call[2] : call[0];
  expect(owned).toEqual({ handle, target: session });
  expect(handle.handleCommand).not.toHaveBeenCalled();
});

it.each([
  { name: "owned listening window", current: true, addressedWindow: "listen-1", accepted: true },
  { name: "foreign listening window", current: true, addressedWindow: "listen-2", accepted: false },
  { name: "replaced listening window", current: false, addressedWindow: "listen-1", accepted: false },
])("routes selected playback export from the $name", async ({ current, addressedWindow, accepted }) => {
  const windowId = "listen-1";
  const windowKindId = "listen";
  const command = { id: EXPORT_PLAYBACK_FILE_ACTION_ID, kind: "shell", args: [] };
  const app = {
    id: fixture.appId, controllerId: "catalogue.editor", role: "editor", defaultModeId: fixture.activeModeId,
    modes: [{ id: fixture.activeModeId }], commands: [command],
    windowKinds: [{ id: windowKindId, bodyKey: windowKindId }],
  };
  const session = { pluginId: fixture.pluginId, instanceId: 7, app, viewState: { activeModeId: fixture.activeModeId } };
  const handle = { pluginId: session.pluginId, handleAction: vi.fn(), handleCommand: vi.fn() };
  const exportMediaFile = vi.fn(async () => {});
  const ref = <T>(value: T) => ({ current: value });
  const provenance = { origin: "user", inputSeq: 13, windowId };
  const outcome = await runShellInput({
    session, hostMode: false, loadedPlugins: [{ handle, manifest: { apps: [app] } }],
    requested: { controllerId: app.controllerId, action: command.id, provenance,
      args: { windowId: addressedWindow, parentDocumentId: "room", revision: "7", generation: "18", variant: 65538, windowConfigGeneration: "11" } },
    entry: { provenance }, hubIdentityGateRef: ref({ capabilityHeld: false }),
    extraWindowInstancesRef: ref([{ id: windowId, windowKindId }]), spawnedIdsRef: ref([]),
    activeWindowIdRef: ref(windowId), activeUtilityByWindowIdRef: ref({}), identityRef: ref(null),
    uiLocale: "en", uiLocaleRef: ref("en"), uiTerminology: "native",
    captureDialogOrigin: () => ({}), captureEffectOwner: () => ({}), completeIntroductionInteraction: () => {},
    isCurrentDialogOrigin: () => true, isCurrentEffectOwner: () => true, windowIsCurrent: () => current,
    directBrowserActorForSession: () => null, dropForSealedInstance: () => false,
    tutorialPlayingRef: ref(false), tutorialRecordingRef: ref(false),
    core: {
      toolRegisters: createToolRegistersV1(), contributorInstancesRef: ref(new Map()), mountedWindowIdsRef: ref(new Set([windowId])), mountedWindowOwnersRef: ref(new Map([[windowId, Symbol(windowId)]])),
      documentLoadGateRef: ref(createDocumentLoadGateV1()), shellStateRef: ref({ pluginRuntime: { session } }),
      documentTransferRef: ref({ exportMediaFile }),
    },
    applied: () => ({ kind: "applied", inputSeq: 13 }),
    refuse: (reason: string) => ({ kind: "refused", inputSeq: 13, reason }),
  } as unknown as Parameters<typeof runShellInput>[0]);
  if (accepted) {
    expect(outcome.kind).toBe("applied");
    expect(exportMediaFile).toHaveBeenCalledWith(session, expect.any(Function), command.id, {
      kind: "artifact-media-export", controllerId: app.controllerId, appInstanceId: 7, outputPort: "playback:out", windowId,
      parentDocumentId: "room", revision: "7", generation: "18", variant: 65538, windowConfigGeneration: "11",
    });
  } else {
    expect(outcome).toMatchObject({ kind: "refused", reason: "owner-mismatch" });
    expect(exportMediaFile).not.toHaveBeenCalled();
  }
  expect(handle.handleAction).not.toHaveBeenCalled();
  expect(handle.handleCommand).not.toHaveBeenCalled();
});
