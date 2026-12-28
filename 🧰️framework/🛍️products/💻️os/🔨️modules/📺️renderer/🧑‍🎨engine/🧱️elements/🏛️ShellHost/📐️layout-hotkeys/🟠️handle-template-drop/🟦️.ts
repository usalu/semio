/** 🟠️ The handle template drop phase of useDirectoryLaneAndLayout. */
import { useCallback, useMemo, useRef } from "../../../⚛️react-port/🟦️.ts";
import { type LocalizedLabel, type WindowLayout, createNamedLayout } from "@semio-tech/framework";
import { setNamedLayout } from "@semio-tech/framework/config/mutations";
import { decodeWorldProjectionTemplateId, worldProjectionSpecIconId, worldProjectionSpecLabel } from "@semio-tech/framework/infinite/world/r3f";
import { type IconName, type WindowTemplateDropPayload } from "@semio-tech/ui-react";
import { type WindowLayoutDropZone, dropWindow } from "@semio-tech/ui-layout";
import { clearPendingWorldProjection, registerPendingWorldProjection } from "../../../🌐️World3dHost/🪟️window-view-store/🟦️.tsx";
import { captureCurrentFrameworkLayout, resolveFrameworkLayoutSeed } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { shellLabelTextV1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🆔️action-ids/🟦️.ts";
import { resolveAppLabel, resolveManifestLabel } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { parsePanelState } from "../../../🛠️ShellHelpers/📌️panel/🟦️.ts";
import { useNamedLayoutHost } from "../../../📌️ChromePanels/🟦️.tsx";
import { type DisplayHostApi } from "../../../📌️ChromePanels/🖥️display-panel/🟦️.tsx";
import { withLocalizedWindowKindLabels } from "../../🧱️built-node-stores/🟦️.ts";
import { seededActiveWindowId } from "../../🎚️shell-model/🟦️.tsx";
import { focusedProgramKeyV1, focusedProgramV1, spawnedGuestLayoutToShellV1, spawnedWindowInstanceIdV1 } from "../../🪟️spawned-program/🟦️.ts";
import type { SpawnedWorkspaceSnapshotV1 } from "../../🪟️spawned-program/🗂️workspace/🟦️.ts";
import type { ShellCoreAfterTutorialOrchestration } from "../../🎥️tutorial-orchestration/🟦️.ts";
import type { useApplyNamedLayoutState } from "../🔸️apply-named-layout/🟦️.ts";

/** 🟡 Builds handleTemplateDrop, displayHostRef, displayLayoutAppId, displayUserLayouts of useDirectoryLaneAndLayout. */
export function useHandleTemplateDropState(core: ShellCoreAfterTutorialOrchestration, applyNamedLayout: ReturnType<typeof useApplyNamedLayoutState>["applyNamedLayout"]) {
  const { session, sessionRef, hostMode, focusedProgram, focusedApp, activeSpawnedEntry, spawnedWorkspacesRef, extraWindowCounterRef, appLabelsOverlay, uiTerminology, uiLocale, extraWindowInstancesRef, dispatch, refreshUi, reportRefreshFault, noteShellCommand, uiNamedLayouts, shellLayout, commitUiPreferenceRef, world3dWindowViewRegistry, writeUtilityRegister } = core;
  const displayOwnerKey = focusedProgramKeyV1(focusedProgram);
  const readDisplayOwner = useCallback(() => {
    const live = sessionRef.current;
    if (!live || !focusedApp) return null;
    const panel = hostMode ? parsePanelState(live.viewState) : null;
    const binding = panel?.spawnedApps.find(entry => entry.id === panel.activeSpawnedId);
    const owner = focusedProgramV1({ pluginId: live.pluginId, appId: live.app.id, instanceId: live.instanceId }, binding);
    return focusedProgramKeyV1(owner) === displayOwnerKey ? { live, binding, app: focusedApp } : null;
  }, [displayOwnerKey, focusedApp, hostMode]);

  const publishSpawnedWorkspace = useCallback((workspace: SpawnedWorkspaceSnapshotV1, app: NonNullable<typeof focusedApp>) => {
    const ownerId = workspace.binding.id;
    const layout = spawnedGuestLayoutToShellV1(ownerId, workspace.layout, app.windowKinds);
    if (!layout) throw new Error("Invalid spawned workspace layout.");
    dispatch({ type: "SET_SHELL_LAYOUT", value: layout });
    dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: workspace.activeWindowId === null ? null : spawnedWindowInstanceIdV1(ownerId, workspace.activeWindowId) });
  }, [dispatch]);

  const handleTemplateDrop = useCallback(
    (payload: WindowTemplateDropPayload, target: WindowLayoutDropZone) => {
      const owner = payload?.ownerKey === displayOwnerKey ? readDisplayOwner() : null;
      if (!owner) return;
      const { live, app, binding } = owner;
      const kind = app.windowKinds.find((entry) => entry.id === payload.windowKindId);
      if (!kind) return;
      const projectionSpec = decodeWorldProjectionTemplateId(payload.templateId);
      const title = projectionSpec ? worldProjectionSpecLabel(projectionSpec) : resolveAppLabel(appLabelsOverlay, "windowKind", kind.id, resolveManifestLabel(kind.label as LocalizedLabel | string, uiTerminology, uiLocale));
      if (binding) {
        const store = spawnedWorkspacesRef.current;
        const workspace = store.read(binding);
        if (!workspace) return;
        try {
          const next = store.dropTemplate(binding, workspace.generation, { windowKindId: kind.id, title, ...(payload.templateId ? { templateId: payload.templateId } : {}) }, target);
          const instanceId = spawnedWindowInstanceIdV1(binding.id, next.activeWindowId!);
          dispatch({ type: "SET_WINDOW_TITLE", windowId: instanceId, title });
          if (projectionSpec) {
            registerPendingWorldProjection(instanceId, projectionSpec);
            dispatch({ type: "SET_WINDOW_ICON", windowId: instanceId, iconId: worldProjectionSpecIconId(projectionSpec) as IconName });
          }
          publishSpawnedWorkspace(next, app);
          noteShellCommand("shell.windowSplit", shellLabelTextV1("ui.shellCommand.windowSplit"), { windowKindId: kind.id, instanceId });
        } catch (error) {
          reportRefreshFault(binding.pluginId, error);
        }
        return;
      }
      extraWindowCounterRef.current += 1;
      const instanceId = `${payload.windowKindId}-${extraWindowCounterRef.current}`;
      if (projectionSpec) registerPendingWorldProjection(instanceId, projectionSpec);
      const nextExtraInstances = [...extraWindowInstancesRef.current, { id: instanceId, windowKindId: payload.windowKindId, title }];
      extraWindowInstancesRef.current = nextExtraInstances;
      dispatch({ type: "SET_EXTRA_WINDOW_INSTANCES", value: nextExtraInstances });
      if (projectionSpec) {
        dispatch({ type: "SET_WINDOW_TITLE", windowId: instanceId, title });
        dispatch({ type: "SET_WINDOW_ICON", windowId: instanceId, iconId: worldProjectionSpecIconId(projectionSpec) as IconName });
      }
      void refreshUi(live, { kind: "full" }, nextExtraInstances).catch((error: unknown) => reportRefreshFault(live.pluginId, error));
      dispatch({
        type: "SET_SHELL_LAYOUT",
        value: (current) => {
          const base =
            current ??
            resolveFrameworkLayoutSeed(app.defaultLayout, withLocalizedWindowKindLabels(app.windowKinds), appLabelsOverlay, uiTerminology, uiLocale).modeLayout;
          return dropWindow(base, { kind: "window", windowKindId: payload.windowKindId, instanceId, ...(payload.templateId ? { templateId: payload.templateId } : {}) }, target);
        },
      });
      dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: instanceId });
      noteShellCommand("shell.windowSplit", shellLabelTextV1("ui.shellCommand.windowSplit"), { windowKindId: payload.windowKindId, instanceId });
    },
    [appLabelsOverlay, displayOwnerKey, readDisplayOwner, publishSpawnedWorkspace, refreshUi, noteShellCommand, uiTerminology, uiLocale],
  );

  const applyDisplayLayout = (layout: WindowLayout) => {
    const owner = readDisplayOwner();
    if (!owner) return;
    const { binding, app } = owner;
    if (!binding) return applyNamedLayout(layout);
    const store = spawnedWorkspacesRef.current;
    const workspace = store.read(binding);
    if (!workspace) return;
    try {
      const seed = resolveFrameworkLayoutSeed(layout, withLocalizedWindowKindLabels(app.windowKinds), appLabelsOverlay, uiTerminology, uiLocale);
      const next = store.replace(binding, workspace.generation, seed.modeLayout, seededActiveWindowId(seed.modeLayout), workspace.nextWindowOrdinal);
      const liveIds = new Set(next.windows.map(window => window.id));
      const retired = workspace.windows.filter(window => !liveIds.has(window.id)).map(window => spawnedWindowInstanceIdV1(binding.id, window.id));
      for (const id of retired) {
        clearPendingWorldProjection(id);
        world3dWindowViewRegistry.retireWindow(id);
        writeUtilityRegister(id, null, null);
      }
      if (retired.length) dispatch({ type: "WINDOWS_RETIRED", windowIds: retired, programIds: [] });
      for (const entry of seed.extraInstances) dispatch({ type: "SET_WINDOW_TITLE", windowId: spawnedWindowInstanceIdV1(binding.id, entry.id), title: entry.title });
      for (const pending of seed.pendingProjections) {
        const projection = decodeWorldProjectionTemplateId(pending.templateId);
        if (projection) registerPendingWorldProjection(spawnedWindowInstanceIdV1(binding.id, pending.windowId), projection);
      }
      publishSpawnedWorkspace(next, app);
    } catch (error) {
      reportRefreshFault(binding.pluginId, error);
    }
  };

  const displayHostRef = useRef<DisplayHostApi | null>(null);
  const displayLayoutAppId = focusedApp?.id ?? "framework-os";
  const displayUserLayouts = useMemo(
    () => Object.entries(uiNamedLayouts[displayLayoutAppId] ?? {}).sort(([left], [right]) => left.localeCompare(right)).map(([layoutId, saved]) => createNamedLayout(layoutId, saved.label, saved.layout, "user")),
    [displayLayoutAppId, uiNamedLayouts],
  );
  const guestLayout = activeSpawnedEntry ? spawnedWorkspacesRef.current.read(activeSpawnedEntry)?.layout : undefined;
  const displayHost = useNamedLayoutHost({
    appId: displayLayoutAppId,
    windowKinds: focusedApp?.windowKinds.map((kind) => ({ ...kind, label: resolveAppLabel(appLabelsOverlay, "windowKind", kind.id, resolveManifestLabel(kind.label as LocalizedLabel | string, uiTerminology, uiLocale)) })) ?? [],
    dragOwner: core.scope.rootRef,
    windowTemplateOwnerKey: displayOwnerKey,
    builtinLayouts: (focusedApp?.namedLayouts ?? []).map((layout) => ({ ...layout, label: resolveManifestLabel(layout.label, uiTerminology, uiLocale) })),
    currentLayout: focusedProgram?.spawnedId
      ? captureCurrentFrameworkLayout(guestLayout ?? null, focusedApp?.defaultLayout)
      : captureCurrentFrameworkLayout(shellLayout, session?.app.defaultLayout),
    onApplyLayout: applyDisplayLayout,
    userLayouts: displayUserLayouts,
    onSaveUserLayout: (layoutId, label, layout) => commitUiPreferenceRef.current(setNamedLayout(displayLayoutAppId, layoutId, { label, layout })),
    onDeleteUserLayout: (layoutId) => commitUiPreferenceRef.current(setNamedLayout(displayLayoutAppId, layoutId, null)),
  });
  displayHostRef.current = displayHost;
  return { handleTemplateDrop, displayHostRef, displayHost };
}
