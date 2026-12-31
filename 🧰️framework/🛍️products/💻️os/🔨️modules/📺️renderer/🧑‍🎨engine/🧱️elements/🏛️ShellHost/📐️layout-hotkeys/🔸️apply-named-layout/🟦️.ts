/** 🔸️ The apply named layout phase of useDirectoryLaneAndLayout. */
import { useCallback, useEffect, useRef } from "../../../⚛️react-port/🟦️.ts";
import { declaredAppFindV1, shellOverridesForAppV1 } from "../../../../../../../../../🔨️modules/🛂️manifest/⌨️shortcuts/🟦️.ts";
import { installAppFindEscapeV1 } from "../../🔎️app-find/🟦️.ts";
import { type AppRole, resolveLayoutForMode, type WindowLayout } from "@semio-tech/framework";
import { SURFACE_ROLE_CONTROL_IDS, roleSwitchRequestV1, stepModeIdV1 } from "../../🔀️surface-switch/🟦️.ts";
import { useActionHotkey } from "@semio-tech/ui-react";
import { windowIdOf } from "@semio-tech/ui-layout";
import { sharedDocumentRoleSwitchRefusedV1 } from "../../🧭️opening/🟦️.ts";
import { type ActiveSession } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { applyFrameworkLayoutSeed, layoutWindows, resolveFrameworkLayoutSeed } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { replayRefusalCodeV1, replayRefusalNoticeTextV1 } from "../../📣️replay-refusal/🟦️.ts";
import { seededActiveWindowId } from "../../🎚️shell-model/🟦️.tsx";
import { withLocalizedWindowKindLabels } from "../../🧱️built-node-stores/🟦️.ts";
import { parsePanelState } from "../../../🛠️ShellHelpers/📌️panel/🟦️.ts";
import { focusedProgramKeyV1, focusedProgramV1, spawnedGuestLayoutToShellV1, spawnedWindowInstanceIdV1 } from "../../🪟️spawned-program/🟦️.ts";
import { clearPendingWorldProjection, registerPendingWorldProjection } from "../../../🌐️World3dHost/🪟️window-view-store/🟦️.tsx";
import { decodeWorldProjectionTemplateId } from "@semio-tech/framework/infinite/world/r3f";
import type { ShellCoreAfterTutorialOrchestration } from "../../🎥️tutorial-orchestration/🟦️.ts";
import type { useScopeState } from "../🔶️scope/🟦️.ts";

/** 🔹 Builds applyNamedLayout, applyModeChange, applyModeStep, switchToSessionRole of useDirectoryLaneAndLayout. */
export function useApplyNamedLayoutState({ canGoForward, goForward, uiKeybindingOverrides, canGoUp, goUp, dispatch, session, appLabelsOverlay, uiTerminology, uiLocale, extraWindowInstancesRef, extraWindowCounterRef, refreshUi, reportRefreshFault, sessionRef, loadedPluginsRef, openDocumentSessionsRef, sharedSpaceAccessRef, showTransientNoticeRef, uiLocaleRef, switchToPluginApp, switchSpawnedRole, focusedSpawnedId, core }: Pick<ReturnType<typeof useScopeState>, "canGoForward" | "goForward" | "uiKeybindingOverrides" | "canGoUp" | "goUp" | "dispatch" | "session" | "appLabelsOverlay" | "uiTerminology" | "uiLocale" | "extraWindowInstancesRef" | "extraWindowCounterRef" | "refreshUi" | "reportRefreshFault" | "sessionRef" | "loadedPluginsRef" | "openDocumentSessionsRef" | "sharedSpaceAccessRef" | "showTransientNoticeRef" | "uiLocaleRef" | "switchToPluginApp" | "switchSpawnedRole" | "focusedSpawnedId"> & { readonly core: ShellCoreAfterTutorialOrchestration }) {
  useActionHotkey(
    "ui.nav.forward",
    useCallback((event: KeyboardEvent) => {
      if (!event.defaultPrevented && canGoForward) goForward();
    }, [canGoForward, goForward]),
    undefined,
    [canGoForward, goForward],
    { overrides: uiKeybindingOverrides },
  );
  useActionHotkey(
    "ui.nav.up",
    useCallback((event: KeyboardEvent) => {
      if (!event.defaultPrevented && canGoUp) goUp();
    }, [canGoUp, goUp]),
    undefined,
    [canGoUp, goUp],
    { overrides: uiKeybindingOverrides },
  );
  useActionHotkey(
    "ui.search.toggle",
    useCallback(() => dispatch({ type: "SET_SEARCH_OPEN", value: (open) => !open }), []),
    undefined,
    [],
    { overrides: uiKeybindingOverrides },
  );
  const appFind = declaredAppFindV1(core.focusedApp ?? session?.app);
  useActionHotkey(
    "ui.find.toggle",
    useCallback(() => dispatch({ type: "SET_FIND_OPEN", value: (open) => !open }), []),
    undefined,
    [appFind !== null],
    { overrides: shellOverridesForAppV1(uiKeybindingOverrides, appFind !== null) },
  );
  useEffect(() => {
    const root = core.scope.rootRef.current;
    if (!root || !appFind || !("panelTabId" in appFind)) return;
    return installAppFindEscapeV1(root, appFind);
  }, [core.scope.rootRef, appFind && "panelTabId" in appFind ? appFind.panelTabId : null, appFind && "fieldKey" in appFind ? appFind.fieldKey : null]);

  const modeRefreshSequence = useRef(0);
  const retireLayoutPanes = useCallback((ids: ReadonlySet<string>) => {
    if (ids.size === 0) return;
    const mounts = core.mountedWindowOwnersRef;
    mounts.reconcile(new Set([...mounts.current.keys()].filter(id => !ids.has(id))));
    for (const id of ids) {
      clearPendingWorldProjection(id);
      core.world3dWindowViewRegistry.retireWindow(id);
    }
    dispatch({ type: "WINDOWS_RETIRED", windowIds: [...ids], programIds: [] });
  }, [core.mountedWindowOwnersRef, core.world3dWindowViewRegistry, dispatch]);
  const publishPrimaryLayout = useCallback((owner: ActiveSession, layout: WindowLayout, visible: boolean) => {
    const previous = visible ? core.shellStateRef.current.layout.shellLayout ?? core.effectiveModeLayoutRef.current : core.sessionLayoutBeforeSpawnRef.current?.layout;
    if (previous) {
      const remainingKinds = new Map(layoutWindows(layout.root).map(window => [windowIdOf(window), window.windowKindId]));
      retireLayoutPanes(new Set(layoutWindows(previous).filter(window => remainingKinds.get(windowIdOf(window)) !== window.windowKindId).map(windowIdOf)));
    }
    const seeded = applyFrameworkLayoutSeed(layout, withLocalizedWindowKindLabels(owner.app.windowKinds), appLabelsOverlay, uiTerminology, uiLocale);
    extraWindowInstancesRef.current = seeded.extraInstances;
    extraWindowCounterRef.current = seeded.extraInstances.length;
    dispatch({ type: "SET_EXTRA_WINDOW_INSTANCES", value: seeded.extraInstances });
    const activeWindowId = seededActiveWindowId(seeded.modeLayout);
    if (visible) {
      dispatch({ type: "SET_SHELL_LAYOUT", value: seeded.modeLayout });
      dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: activeWindowId });
    } else {
      core.sessionLayoutBeforeSpawnRef.current = { layout: seeded.modeLayout, activeWindowId };
    }
    return seeded;
  }, [core.shellStateRef, core.effectiveModeLayoutRef, core.sessionLayoutBeforeSpawnRef, appLabelsOverlay, uiTerminology, uiLocale, extraWindowInstancesRef, extraWindowCounterRef, dispatch, retireLayoutPanes]);
  const applyNamedLayout = useCallback((layout: WindowLayout) => {
    if (!session) return;
    modeRefreshSequence.current += 1;
    const seeded = publishPrimaryLayout(session, layout, true);
    void refreshUi(session, { kind: "full" }, seeded.extraInstances).catch((error: unknown) => reportRefreshFault(session.pluginId, error));
  }, [session, publishPrimaryLayout, refreshUi, reportRefreshFault]);

  const applyModeChange = useCallback(
    (modeId: string, targetSpawnedId: string | null = focusedSpawnedId) => {
      const focused = targetSpawnedId === focusedSpawnedId;
      if (targetSpawnedId !== null) {
        const live = sessionRef.current;
        const binding = live ? parsePanelState(live.viewState)?.spawnedApps.find(entry => entry.id === targetSpawnedId && (!focused || entry.id === parsePanelState(live.viewState)?.activeSpawnedId)) : undefined;
        const app = binding ? loadedPluginsRef.current.find(entry => entry.handle.pluginId === binding.pluginId)?.manifest.apps.find(candidate => candidate.id === binding.appId) : undefined;
        const workspace = binding ? core.spawnedWorkspacesRef.current.read(binding) : undefined;
        if (!binding || !app || !workspace || !app.modes.some(mode => mode.id === modeId)) return false;
        if (workspace.activeModeId === modeId) return true;
        const layout = resolveLayoutForMode(app, modeId);
        const seed = layout ? resolveFrameworkLayoutSeed(layout, withLocalizedWindowKindLabels(app.windowKinds), appLabelsOverlay, uiTerminology, uiLocale) : null;
        const guestLayout = seed?.modeLayout ?? workspace.layout;
        const guestActive = seed ? seededActiveWindowId(guestLayout) : workspace.activeWindowId;
        const shellLayout = spawnedGuestLayoutToShellV1(binding.id, guestLayout, app.windowKinds);
        if (!shellLayout) return false;
        const next = core.spawnedWorkspacesRef.current.changeMode(binding, workspace.generation, modeId, guestLayout, guestActive);
        const remainingKinds = new Map(next.windows.map(window => [window.id, window.windowKindId]));
        retireLayoutPanes(new Set(workspace.windows.filter(window => remainingKinds.get(window.id) !== window.windowKindId)
          .map(window => spawnedWindowInstanceIdV1(binding.id, window.id))));
        for (const pending of seed?.pendingProjections ?? []) {
          const projection = decodeWorldProjectionTemplateId(pending.templateId);
          if (projection) registerPendingWorldProjection(spawnedWindowInstanceIdV1(binding.id, pending.windowId), projection);
        }
        if (focused) {
          dispatch({ type: "SET_SHELL_LAYOUT", value: shellLayout });
          dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: guestActive === null ? null : spawnedWindowInstanceIdV1(binding.id, guestActive) });
        }
        return true;
      }
      const owner = sessionRef.current;
      if (!owner || !owner.app.modes.some(mode => mode.id === modeId)) return false;
      if ((owner.viewState.activeModeId ?? owner.app.defaultModeId) === modeId) return true;
      const layout = resolveLayoutForMode(owner.app, modeId);
      dispatch({
        type: "SET_SESSION",
        value: (current) => {
          if (!current || current.pluginId !== owner.pluginId || current.app.id !== owner.app.id || current.instanceId !== owner.instanceId) return current;
          const activeTool = core.toolRegisters.forApp(focusedProgramKeyV1(focusedProgramV1({ ...owner, appId: owner.app.id }, null))).read().value;
          return { ...current, viewState: { ...current.viewState, activeModeId: modeId, activeToolId: activeTool ?? undefined } };
        },
      });
      const appliedSession = () => {
        const live = core.shellStateRef.current.pluginRuntime.session;
        return live && live.pluginId === owner.pluginId && live.app.id === owner.app.id && live.instanceId === owner.instanceId && live.viewState.activeModeId === modeId ? live : null;
      };
      if (layout) {
        const live = appliedSession();
        if (!live) return false;
        publishPrimaryLayout(live, layout, focused);
      }
      const sequence = ++modeRefreshSequence.current;
      queueMicrotask(() => {
        if (sequence !== modeRefreshSequence.current) return;
        const live = appliedSession();
        if (!live) return;
        const { extraWindowInstances } = core.shellStateRef.current.layout;
        void refreshUi(live, { kind: "full" }, extraWindowInstances).catch((error: unknown) => reportRefreshFault(live.pluginId, error));
      });
      return true;
    },
    [appLabelsOverlay, refreshUi, uiTerminology, uiLocale, focusedSpawnedId, core, loadedPluginsRef, sessionRef, dispatch, reportRefreshFault, publishPrimaryLayout, retireLayoutPanes],
  );

  /** 🎛️⌨️ Keyboard half of the navbar mode group: cycles `session.app.modes` by one step, wrapping.
   * Positional rather than one binding per mode id because mode ids are plugin-authored while
   * `SHELL_KEYBINDINGS` is a static framework table — see its own doc comment. Reads `sessionRef` so
   * the bound callback survives every session change without re-arming the listener. */
  const applyModeStep = useCallback(
    (step: 1 | -1) => {
      const current = sessionRef.current;
      if (!current) return;
      const panel = focusedSpawnedId === null ? null : parsePanelState(current.viewState);
      const binding = panel?.spawnedApps.find(entry => entry.id === focusedSpawnedId && entry.id === panel.activeSpawnedId);
      const app = binding ? loadedPluginsRef.current.find(entry => entry.handle.pluginId === binding.pluginId)?.manifest.apps.find(candidate => candidate.id === binding.appId) : undefined;
      const workspace = binding ? core.spawnedWorkspacesRef.current.read(binding) : undefined;
      if (focusedSpawnedId !== null && (!app || !workspace)) return;
      const modeApp = app ?? current.app;
      const next = stepModeIdV1(modeApp.modes.map(mode => mode.id), workspace?.activeModeId ?? current.viewState.activeModeId ?? modeApp.defaultModeId, step);
      if (next) applyModeChange(next);
    },
    [applyModeChange, focusedSpawnedId, core],
  );

  /** 👁️✏️⌨️ Switches the mounted session to this plugin's OTHER surface for the open document's dialect.
   * Every `session.app.role` gate (VCS check-in, mutation-command filtering, the viewer mutation
   * refusal, `canonicalSurfaceId` scope validation) reads the live session, so swapping `session.app`
   * flips all of them in one step — nothing here reproduces a role rule. */
  const switchToSessionRole = useCallback(
    async (role: AppRole): Promise<void> => {
      const current = sessionRef.current;
      const refuse = (): void => showTransientNoticeRef.current(replayRefusalNoticeTextV1("role-switch-unavailable", uiLocaleRef.current), "warning", replayRefusalCodeV1("role-switch-unavailable"));
      if (!current) return refuse();
      const panel = focusedSpawnedId === null ? null : parsePanelState(current.viewState);
      const spawned = panel?.spawnedApps.find((entry) => entry.id === panel.activeSpawnedId);
      const pluginId = spawned?.pluginId ?? current.pluginId;
      const instanceId = spawned?.instanceId ?? current.instanceId;
      const appId = spawned?.appId ?? current.app.id;
      const apps = loadedPluginsRef.current.find((entry) => entry.handle.pluginId === pluginId)?.manifest.apps ?? [];
      const app = apps.find((candidate) => candidate.id === appId);
      if (app === undefined) return refuse();
      const asked = roleSwitchRequestV1(apps, app.dialect, app.role, role);
      if (asked.kind === "none") return;
      if (asked.kind === "unavailable") return refuse();
      const target = asked.app;
      const owner = [...openDocumentSessionsRef.current.values()].find((entry) => entry.session.pluginId === pluginId && entry.session.instanceId === instanceId && entry.session.app.id === appId);
      if (spawned !== undefined && owner === undefined) return;
      const scope = owner?.scope;
      if (scope !== undefined && sharedDocumentRoleSwitchRefusedV1(sharedSpaceAccessRef.current.get(scope.spaceId) ?? null, role)) {
        showTransientNoticeRef.current(replayRefusalNoticeTextV1("view-only-access", uiLocaleRef.current), "warning", replayRefusalCodeV1("view-only-access"));
        return;
      }
      if (spawned !== undefined) await switchSpawnedRole(spawned, target);
      else await switchToPluginApp(pluginId, target.id, undefined, current);
    },
    [focusedSpawnedId, switchSpawnedRole, switchToPluginApp],
  );

  useActionHotkey(
    "ui.shell.mode.next",
    useCallback(() => applyModeStep(1), [applyModeStep]),
    { preventDefault: true },
    [applyModeStep],
    { overrides: uiKeybindingOverrides },
  );
  useActionHotkey(
    "ui.shell.mode.previous",
    useCallback(() => applyModeStep(-1), [applyModeStep]),
    { preventDefault: true },
    [applyModeStep],
    { overrides: uiKeybindingOverrides },
  );
  useActionHotkey(
    SURFACE_ROLE_CONTROL_IDS.editor,
    useCallback(() => void switchToSessionRole("editor").catch((switchError) => console.error("role switch to editor failed", switchError)), [switchToSessionRole]),
    { preventDefault: true },
    [switchToSessionRole],
    { overrides: uiKeybindingOverrides },
  );
  useActionHotkey(
    SURFACE_ROLE_CONTROL_IDS.viewer,
    useCallback((event: KeyboardEvent) => {
      if (event.defaultPrevented) return;
      event.preventDefault();
      void switchToSessionRole("viewer").catch((switchError) => console.error("role switch to viewer failed", switchError));
    }, [switchToSessionRole]),
    undefined,
    [switchToSessionRole],
    { overrides: uiKeybindingOverrides },
  );
  return { applyNamedLayout, applyModeChange, switchToSessionRole };
}
