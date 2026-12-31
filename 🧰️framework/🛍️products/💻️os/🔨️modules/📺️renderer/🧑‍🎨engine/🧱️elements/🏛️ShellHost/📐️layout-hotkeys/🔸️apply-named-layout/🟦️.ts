/** 🔸️ The apply named layout phase of useDirectoryLaneAndLayout. */
import { activeToolForModeV1 } from "./mode-tools.ts";
import { useCallback, useEffect, useRef } from "../../../⚛️react-port/🟦️.ts";
import { declaredAppFindV1, shellOverridesForAppV1 } from "../../../../../../../../../🔨️modules/🛂️manifest/⌨️shortcuts/🟦️.ts";
import { installAppFindEscapeV1 } from "../../🔎️app-find/🟦️.ts";
import { type AppRole, resolveLayoutForMode, type WindowLayout } from "@semio-tech/framework";
import { SURFACE_ROLE_CONTROL_IDS, roleSwitchRequestV1, stepModeIdV1 } from "../../🔀️surface-switch/🟦️.ts";
import { useActionHotkey } from "@semio-tech/ui-react";
import { sharedDocumentRoleSwitchRefusedV1 } from "../../🧭️opening/🟦️.ts";
import { type ActiveSession } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { applyFrameworkLayoutSeed, resolveFrameworkLayoutSeed } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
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
  const applyNamedLayout = useCallback(
    (layout: WindowLayout) => {
      if (!session) return;
      modeRefreshSequence.current += 1;
      const seeded = applyFrameworkLayoutSeed(layout, withLocalizedWindowKindLabels(session.app.windowKinds), appLabelsOverlay, uiTerminology, uiLocale);
      extraWindowInstancesRef.current = seeded.extraInstances;
      extraWindowCounterRef.current = seeded.extraInstances.length;
      dispatch({ type: "SET_EXTRA_WINDOW_INSTANCES", value: seeded.extraInstances });
      dispatch({ type: "SET_SHELL_LAYOUT", value: seeded.modeLayout });
      dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: seededActiveWindowId(seeded.modeLayout) });
      void refreshUi(session, { kind: "full" }, seeded.extraInstances).catch((error: unknown) => reportRefreshFault(session.pluginId, error));
    },
    [session, appLabelsOverlay, refreshUi, uiTerminology, uiLocale],
  );

  const applyModeChange = useCallback(
    (modeId: string, targetSpawnedId: string | null = focusedSpawnedId) => {
      const toolForMode = (program: Parameters<typeof focusedProgramKeyV1>[0], modes: Parameters<typeof activeToolForModeV1>[0]) => {
        const cell = core.toolRegisters.forApp(focusedProgramKeyV1(program));
        const active = cell.read().value;
        const next = activeToolForModeV1(modes, modeId, active);
        if (next !== active) core.writeToolRegister(next, null, cell);
        return next;
      };
      const focused = targetSpawnedId === focusedSpawnedId;
      if (targetSpawnedId !== null) {
        const live = sessionRef.current;
        const binding = live ? parsePanelState(live.viewState)?.spawnedApps.find(entry => entry.id === targetSpawnedId && (!focused || entry.id === parsePanelState(live.viewState)?.activeSpawnedId)) : undefined;
        const app = binding ? loadedPluginsRef.current.find(entry => entry.handle.pluginId === binding.pluginId)?.manifest.apps.find(candidate => candidate.id === binding.appId) : undefined;
        const workspace = binding ? core.spawnedWorkspacesRef.current.read(binding) : undefined;
        if (!binding || !app || !workspace || !app.modes.some(mode => mode.id === modeId) || workspace.activeModeId === modeId) return;
        const layout = resolveLayoutForMode(app, modeId);
        const seed = layout ? resolveFrameworkLayoutSeed(layout, withLocalizedWindowKindLabels(app.windowKinds), appLabelsOverlay, uiTerminology, uiLocale) : null;
        const guestLayout = seed?.modeLayout ?? workspace.layout;
        const guestActive = seed ? seededActiveWindowId(guestLayout) : workspace.activeWindowId;
        const shellLayout = spawnedGuestLayoutToShellV1(binding.id, guestLayout, app.windowKinds);
        if (!shellLayout) return;
        const next = core.spawnedWorkspacesRef.current.changeMode(binding, workspace.generation, modeId, guestLayout, guestActive);
        const liveIds = new Set(next.windows.map(window => window.id));
        const retired = workspace.windows.filter(window => !liveIds.has(window.id)).map(window => spawnedWindowInstanceIdV1(binding.id, window.id));
        for (const id of retired) { clearPendingWorldProjection(id); core.world3dWindowViewRegistry.retireWindow(id); core.writeUtilityRegister(id, null, null); }
        if (retired.length) dispatch({ type: "WINDOWS_RETIRED", windowIds: retired, programIds: [] });
        for (const pending of seed?.pendingProjections ?? []) {
          const projection = decodeWorldProjectionTemplateId(pending.templateId);
          if (projection) registerPendingWorldProjection(spawnedWindowInstanceIdV1(binding.id, pending.windowId), projection);
        }
        toolForMode(focusedProgramV1(null, binding), app.modes);
        if (!focused) return;
        dispatch({ type: "SET_SHELL_LAYOUT", value: shellLayout });
        dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: guestActive === null ? null : spawnedWindowInstanceIdV1(binding.id, guestActive) });
        return;
      }
      const owner = sessionRef.current;
      if (!owner || !owner.app.modes.some(mode => mode.id === modeId)) return;
      const nextTool = toolForMode(focusedProgramV1({ ...owner, appId: owner.app.id }, null), owner.app.modes);
      dispatch({
        type: "SET_SESSION",
        value: (current) => {
          if (!current || current.pluginId !== owner.pluginId || current.app.id !== owner.app.id || current.instanceId !== owner.instanceId) return current;
          const layout = resolveLayoutForMode(current.app, modeId);
          const nextSession: ActiveSession = { ...current, viewState: { ...current.viewState, activeModeId: modeId, activeToolId: nextTool ?? undefined } };
          if (layout) {
            const seeded = applyFrameworkLayoutSeed(layout, withLocalizedWindowKindLabels(current.app.windowKinds), appLabelsOverlay, uiTerminology, uiLocale);
            extraWindowInstancesRef.current = seeded.extraInstances;
            extraWindowCounterRef.current = seeded.extraInstances.length;
            dispatch({ type: "SET_EXTRA_WINDOW_INSTANCES", value: seeded.extraInstances });
            if (focused) {
              dispatch({ type: "SET_SHELL_LAYOUT", value: seeded.modeLayout });
              dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: seededActiveWindowId(seeded.modeLayout) });
            } else {
              core.sessionLayoutBeforeSpawnRef.current = { layout: seeded.modeLayout, activeWindowId: seededActiveWindowId(seeded.modeLayout) };
            }
            const sequence = ++modeRefreshSequence.current;
            queueMicrotask(() => {
              if (sequence !== modeRefreshSequence.current) return;
              const { pluginRuntime: { session: live }, layout: { extraWindowInstances } } = core.shellStateRef.current;
              if (!live || live.pluginId !== owner.pluginId || live.app.id !== owner.app.id || live.instanceId !== owner.instanceId || live.viewState.activeModeId !== modeId) return;
              void refreshUi(live, { kind: "full" }, extraWindowInstances).catch((error: unknown) => reportRefreshFault(live.pluginId, error));
            });
          }
          return nextSession;
        },
      });
    },
    [appLabelsOverlay, refreshUi, uiTerminology, uiLocale, focusedSpawnedId, core],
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
