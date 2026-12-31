/** 🔸️ The canvas phase of useCanvasAndFooter. */
import type { ProgramRetirementLeaseV1 } from "../../🚪️program-retirement/🟦️.ts";
import { useEffect, useMemo, useRef } from "../../../⚛️react-port/🟦️.ts";
import { type LocalizedLabel } from "@semio-tech/framework";
import { dropWindow, stackPathOf } from "@semio-tech/ui-layout";
import { modeLayoutStacksV1 } from "../../⌨️window-scope/🟦️.ts";
import { captureWindowMountV1 } from "../../⌨️window-scope/mount.ts";
import { windowHostEventActionV1 } from "../../📨️window-invocation/🟦️.ts";
import { spawnedIdOfWindowInstanceV1, spawnedWindowInstanceIdV1 } from "../../🪟️spawned-program/🟦️.ts";
import { App, Canvas, CanvasSkeleton, cn, loadingBorderClass, Mode, uiDataLabel } from "@semio-tech/ui-react";
import { ShellFaultBoundary } from "../../../🐚️Shell/🧯️fault-boundary/🟦️.tsx";
import { clearPendingWorldProjection } from "../../../🌐️World3dHost/🪟️window-view-store/🟦️.tsx";
import { wireLabel } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { appBreadcrumb, resolveAppBreadcrumb, resolveArtifactByAppId, resolveFrameworkLayoutSeed } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { buildSpacePanelState, parsePanelState } from "../../../🛠️ShellHelpers/📌️panel/🟦️.ts";
import { resolveAppLabel, resolveManifestLabel, shellLabel } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { shellLabelTextV1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🆔️action-ids/🟦️.ts";
import { PluginRecoveryPanel, ShellRouteNotFoundPage } from "../../../📌️ChromePanels/🟦️.tsx";
import { withLocalizedWindowKindLabels } from "../../🧱️built-node-stores/🟦️.ts";
import type { ShellCoreAfterPanelHosting } from "../../📋️panel-hosting/🟦️.tsx";
import type { buildPluginFilterState } from "../🔶️plugin-filter/🟦️.tsx";
import { LocalFilesV1 } from "../../🗂️local-catalog/📂️files/🟦️.tsx";
import { useShellScope } from "@semio-tech/ui-react";
import { documentsForShellV1 } from "../../../📚️DocumentLibrary/🪝️shell/🟦️.tsx";
import { useLastDocumentV1 } from "../../🗂️local-documents/🟦️.tsx";
import { deriveSavedStateV1 } from "../../../🛠️ShellHelpers/💾️saved-state/🟦️.ts";
import { windowFaultTextV1 } from "../../🩺️fault/🟦️.ts";
import { pluginActorTraps } from "../../../🔌️PluginRuntime/🟦️.tsx";
import { browserRecoveryV1 } from "../../🛟️browser-recovery/🟦️.tsx";
import { CanvasNavigationBarV1 } from "./navigation.tsx";

/** 🔹 Builds canvas of useCanvasAndFooter. */
export function useCanvas({ mountedWindowOwnersRef, shellState, hostMode, notFoundPath, navigateShellUri, primaryPluginId, pluginSupervisorById, dispatch, reloadPlugin, uninstallPlugin, error, sessionFault, session, initialExampleReady, uiTerminology, hostAppId, panel, onAction, openSpaceIdRef, loadedPlugins, appLabelsOverlay, uiLocale, applyModeChange, mobile, modeWindows, effectiveModeLayout, activeWindowId, handleActiveWindowChange, handleModeLayoutChange, handleTemplateDrop, noteShellCommand, effectiveModeLayoutRef, updateSpacePanel, world3dWindowViewRegistry, writeUtilityRegister, extraWindowInstancesRef, spawnedIds, extraWindowCounterRef, refreshUi, reportRefreshFault, localCatalog, currentDocumentRuntimeKey, openKeptFile, sessionRef, admitProgramRetirementRef, requestCloseDocument, openDocumentSessionsRef, updateSpacePanelFrom, spawnedWorkspacesRef }: Pick<ReturnType<typeof buildPluginFilterState>, "hostMode" | "notFoundPath" | "navigateShellUri" | "primaryPluginId" | "pluginSupervisorById" | "dispatch" | "reloadPlugin" | "uninstallPlugin" | "error" | "sessionFault" | "session" | "initialExampleReady" | "uiTerminology" | "hostAppId" | "panel" | "onAction" | "openSpaceIdRef" | "loadedPlugins" | "appLabelsOverlay" | "uiLocale" | "applyModeChange" | "mobile" | "modeWindows" | "effectiveModeLayout" | "activeWindowId" | "handleActiveWindowChange" | "handleModeLayoutChange" | "handleTemplateDrop" | "noteShellCommand" | "effectiveModeLayoutRef" | "updateSpacePanel" | "world3dWindowViewRegistry" | "writeUtilityRegister" | "extraWindowInstancesRef" | "spawnedIds" | "extraWindowCounterRef" | "refreshUi" | "reportRefreshFault" | "localCatalog" | "currentDocumentRuntimeKey" | "openKeptFile" | "sessionRef" | "admitProgramRetirementRef" | "requestCloseDocument" | "openDocumentSessionsRef" | "updateSpacePanelFrom"> & Pick<ShellCoreAfterPanelHosting, "spawnedWorkspacesRef" | "shellState" | "mountedWindowOwnersRef">) {
  const { ShellDocumentSwitchCoverV1, ShellDocumentLibraryV1 } = documentsForShellV1(useShellScope().rootRef);
  const closingWindowIdsRef = useRef(new Map<string, symbol>());
  const closeOrderRef = useRef<Promise<void>>(Promise.resolve());
  const statuses = shellState.sync.syncStatusByDocumentId;
  const shown = currentDocumentRuntimeKey === null ? undefined : openDocumentSessionsRef.current.get(currentDocumentRuntimeKey);
  const shownFolder = shown?.scope === undefined ? shown?.persistenceBindings?.find((binding) => binding.kind === "folder") : undefined;
  useLastDocumentV1(shown && shownFolder?.kind === "folder" ? { pluginId: shown.session.pluginId, appId: shown.session.app.id, documentId: shown.documentId, path: shownFolder.path } : null, activeWindowId, handleActiveWindowChange);
  useEffect(() => {
    for (const [id, mount] of closingWindowIdsRef.current) {
      if (mountedWindowOwnersRef.current.get(id) !== mount) closingWindowIdsRef.current.delete(id);
    }
  }, [effectiveModeLayout, mountedWindowOwnersRef]);
  const canvas = useMemo(() => {
    if (hostMode && notFoundPath !== null) {
      return <ShellRouteNotFoundPage path={notFoundPath} onHome={() => navigateShellUri("/")} />;
    }
    const supervisorPluginId = [session?.pluginId, primaryPluginId].find((id) => id && (pluginSupervisorById[id] === "crashed" || pluginSupervisorById[id] === "quarantined")) ?? primaryPluginId;
    const supervisorState = supervisorPluginId ? pluginSupervisorById[supervisorPluginId] : undefined;
    if (supervisorState === "crashed" || supervisorState === "quarantined") {
      const recovery = supervisorPluginId === primaryPluginId ? browserRecoveryV1() : null;
      if (recovery) return recovery.render(uiLocale);
      return (
        <PluginRecoveryPanel
          pluginId={supervisorPluginId!}
          quarantined={supervisorState === "quarantined"}
          started={initialExampleReady}
          onRestart={() => {
            if (pluginActorTraps.restart(supervisorPluginId!)) {
              dispatch({ type: "SET_PLUGIN_SUPERVISOR", pluginId: supervisorPluginId!, value: "running" });
              return;
            }
            dispatch({ type: "SET_PLUGIN_SUPERVISOR", pluginId: supervisorPluginId!, value: "restarting" });
            void reloadPlugin(supervisorPluginId!);
          }}
          onDisable={() => {
            dispatch({ type: "SET_PLUGIN_SUPERVISOR", pluginId: supervisorPluginId!, value: "quarantined" });
            if (supervisorPluginId !== primaryPluginId) void uninstallPlugin(supervisorPluginId!);
          }}
        />
      );
    }
    if (error)
      return (
        <p className="p-double text-sm text-destructive" role="alert" data-semio-os-shell-error="" data-semio-window-fault={sessionFault?.class ?? "unknown"} data-semio-window-fault-code={sessionFault?.code ?? ""} data-semio-window-fault-origin={sessionFault?.origin ?? ""} title={sessionFault?.notice ? error : undefined}>
          {uiDataLabel(windowFaultTextV1(sessionFault, error, uiLocale))}
        </p>
      );
    if (!session || !initialExampleReady) return (
      <div className="relative h-full w-full">
        <CanvasSkeleton label={shellLabel("ui.common.loadingPlugins")} className={cn(loadingBorderClass, "h-full w-full")} />
        <ShellDocumentSwitchCoverV1 locale={uiLocale} />
      </div>
    );
    const modes = session.app.modes.length > 0 ? session.app.modes : [{ id: session.app.id, label: appBreadcrumb(resolveAppBreadcrumb(session.app, uiTerminology, uiLocale)) }];
    const studioHomeBar =
      hostMode && session.app.id === hostAppId && !panel?.activeSpawnedId ? (
        <CanvasNavigationBarV1 label={shellLabel("ui.common.home")} onBack={() => onAction({ controllerId: session.app.controllerId, action: "goHome" })} />
      ) : null;
    const focusedSpawned = panel?.activeSpawnedId ? panel.spawnedApps.find((entry) => entry.id === panel.activeSpawnedId) : undefined;
    const focusedBar = focusedSpawned ? (
      <CanvasNavigationBarV1
        label={shellLabel("ui.common.backToWorkflow")}
        breadcrumb={appBreadcrumb(resolveArtifactByAppId(loadedPlugins, focusedSpawned.appId, focusedSpawned.breadcrumb, uiTerminology, uiLocale))}
        onBack={() => (openSpaceIdRef.current ? navigateShellUri(`/spaces/${openSpaceIdRef.current}`) : onAction({ controllerId: session.app.controllerId, action: "closeFocusedInstance" }))}
      />
    ) : null;
    const body = (
      <div className="relative flex h-full min-h-0 flex-col overflow-hidden">
        <ShellDocumentLibraryV1 locale={uiLocale} />
        <ShellDocumentSwitchCoverV1 locale={uiLocale} />
        {studioHomeBar}
        {focusedBar}
        {hostMode && <LocalFilesV1 documents={localCatalog.documents} locale={uiLocale} activeDocumentId={currentDocumentRuntimeKey === null ? null : openDocumentSessionsRef.current.get(currentDocumentRuntimeKey)?.documentId ?? null} persisted={new Set(Object.entries(statuses).filter(([, status]) => deriveSavedStateV1(status).kind === "saved").map(([id]) => openDocumentSessionsRef.current.get(id)?.documentId ?? id))} onOpen={openKeptFile} />}
        <div className="min-h-0 flex-1">
          <ShellFaultBoundary boundaryId="session-canvas" fallbackLabel={shellLabel("ui.common.renderError")}>
            <App
            modes={modes.map((mode) => ({ id: mode.id, label: wireLabel(resolveAppLabel(appLabelsOverlay, "mode", mode.id, resolveManifestLabel(mode.label as LocalizedLabel | string, uiTerminology, uiLocale))), children: null }))}
            activeModeId={session.viewState.activeModeId ?? modes[0]?.id ?? session.app.id}
            onActiveModeChange={applyModeChange}
            chrome={false}
          >
            <Mode
              className="h-full w-full"
              mobile={mobile}
              windows={modeWindows}
              layout={effectiveModeLayout}
              activeWindowId={activeWindowId}
              onActiveWindowChange={handleActiveWindowChange}
              onLayoutChange={handleModeLayoutChange}
              onTemplateDrop={mobile ? undefined : handleTemplateDrop}
              keepLastWindow={!hostMode}
              onWindowClose={async (windowId) => {
                const mount = mountedWindowOwnersRef.current.get(windowId);
                if (mount === undefined) return false;
                const paneIsCurrent = captureWindowMountV1(() => mountedWindowOwnersRef.current, windowId, mount);
                const ownsClose = () => {
                  const live = sessionRef.current;
                  return paneIsCurrent() && live?.pluginId === session.pluginId && live.instanceId === session.instanceId && live.app.id === session.app.id;
                };
                const previousClose = closeOrderRef.current;
                let release!: () => void;
                closeOrderRef.current = new Promise<void>((resolve) => { release = resolve; });
                await previousClose;
                if (!ownsClose() || closingWindowIdsRef.current.get(windowId) === mount) {
                  release();
                  return false;
                }
                closingWindowIdsRef.current.set(windowId, mount);
                let accepted = false, retirement: ProgramRetirementLeaseV1 | null = null;
                try {
                const closedSpawnedId = hostMode && panel ? spawnedIdOfWindowInstanceV1(windowId, panel.spawnedApps.map((entry) => entry.id)) : null;
                const closedSpawned = panel?.spawnedApps.find((entry) => entry.id === closedSpawnedId);
                  const closedApp = closedSpawned ? loadedPlugins.find((entry) => entry.handle.pluginId === closedSpawned.pluginId)?.manifest.apps.find((candidate) => candidate.id === closedSpawned.appId) : undefined;
                  const mountedWindowIds = modeLayoutStacksV1(effectiveModeLayoutRef.current).flatMap((stack) => [...stack.windowIds]);
                  if (!mountedWindowIds.includes(windowId)) return false;
                  const workspace = closedSpawned ? spawnedWorkspacesRef.current.read(closedSpawned) : undefined;
                  if (closedSpawned && !workspace) return false;
                  const closedInstances = closedSpawned && workspace ? workspace.windows.map(instance => ({ ...instance, id: spawnedWindowInstanceIdV1(closedSpawned.id, instance.id) })) : [];
                  const ownsProgram = (): boolean => {
                    if (!ownsClose()) return false;
                    if (!closedSpawned) return true;
                    const current = sessionRef.current === null ? null : parsePanelState(sessionRef.current.viewState);
                    return current?.spawnedApps.some((entry) => entry.id === closedSpawnedId && entry.pluginId === closedSpawned.pluginId && entry.appId === closedSpawned.appId && entry.instanceId === closedSpawned.instanceId) === true;
                  };
                  const ownsLastPane = () => {
                    if (!closedSpawned || !ownsProgram()) return false;
                    const live = spawnedWorkspacesRef.current.read(closedSpawned);
                    return live !== undefined && !live.windows.some((instance) => {
                      const id = spawnedWindowInstanceIdV1(closedSpawned.id, instance.id);
                      const owner = mountedWindowOwnersRef.current.get(id);
                      return id !== windowId && owner !== undefined && closingWindowIdsRef.current.get(id) !== owner;
                    });
                  };
                  if (!ownsProgram()) return false;
                  if (closedSpawned && ownsLastPane()) {
                    const handle = loadedPlugins.find(entry => entry.handle.pluginId === closedSpawned.pluginId)?.handle;
                    if (!handle || !closedApp) return false;
                    retirement = await admitProgramRetirementRef.current([{ handle, name: closedSpawned.label, session: { pluginId: closedSpawned.pluginId, instanceId: closedSpawned.instanceId, app: closedApp, viewState: sessionRef.current?.viewState ?? session.viewState } }], ownsLastPane);
                    if (retirement === null || !retirement.current()) return false;
                  } else {
                    const controllerId = closedSpawned ? closedApp?.controllerId : session.app.controllerId;
                    if (!controllerId) return false;
                    await onAction(windowHostEventActionV1(controllerId, windowId, "retiring"));
                  }
                  if (!ownsProgram()) return false;
                  await noteShellCommand("shell.windowClose", shellLabelTextV1("ui.shellCommand.windowClose"), { windowId });
                  if (!ownsProgram()) return false;
                  if (closedSpawned && retirement !== null) {
                    if (!await retirement.retire(() => {
                      updateSpacePanelFrom((latest) => {
                        if (latest === null) return buildSpacePanelState([], panel!.activePanelTab);
                        const nextSpawned = latest.spawnedApps.filter(entry => entry.id !== closedSpawnedId || entry.pluginId !== closedSpawned.pluginId || entry.appId !== closedSpawned.appId || entry.instanceId !== closedSpawned.instanceId);
                        return buildSpacePanelState(nextSpawned, latest.activePanelTab, latest.activeSpawnedId === closedSpawnedId ? nextSpawned[0]?.id : latest.activeSpawnedId);
                      });
                      spawnedWorkspacesRef.current.retire(closedSpawned);
                      world3dWindowViewRegistry.retireOwner(`${closedSpawned.pluginId}:${closedSpawned.appId}:${closedSpawned.instanceId}`);
                      for (const instance of closedInstances) writeUtilityRegister(instance.id, null, null);
                    })) return false;
                  }
                  if (!ownsClose()) return false;
                clearPendingWorldProjection(windowId);
                world3dWindowViewRegistry.retireWindow(windowId);
                dispatch({ type: "WINDOWS_RETIRED", windowIds: [windowId], programIds: [] });
                dispatch({
                  type: "SET_EXTRA_WINDOW_INSTANCES",
                  value: (current) => {
                    const next = current.filter((entry) => entry.id !== windowId);
                    extraWindowInstancesRef.current = next;
                    return next;
                  },
                });
                dispatch({
                  type: "SET_SHELL_LAYOUT",
                  value: (current) => current ?? resolveFrameworkLayoutSeed(session.app.defaultLayout, withLocalizedWindowKindLabels(session.app.windowKinds), appLabelsOverlay, uiTerminology, uiLocale).modeLayout,
                });
                accepted = true;
                return true;
                } finally {
                  retirement?.release();
                  if (!accepted && closingWindowIdsRef.current.get(windowId) === mount) closingWindowIdsRef.current.delete(windowId);
                  release();
                }
              }}
              onWindowOpenInNewWindow={(windowId) => {
                if (!session) return;
                if (spawnedIdOfWindowInstanceV1(windowId, spawnedIds) !== null) return;
                const extra = extraWindowInstancesRef.current.find((entry) => entry.id === windowId);
                const windowKindId = extra?.windowKindId ?? session.app.windowKinds.find((kind) => kind.id === windowId)?.id;
                if (!windowKindId) return;
                const kind = session.app.windowKinds.find((entry) => entry.id === windowKindId);
                if (!kind) return;
                extraWindowCounterRef.current += 1;
                const instanceId = `${windowKindId}-${extraWindowCounterRef.current}`;
                const title = resolveAppLabel(
                  appLabelsOverlay,
                  "windowKind",
                  kind.id,
                  resolveManifestLabel(kind.label as LocalizedLabel | string, uiTerminology, uiLocale),
                );
                const nextExtraInstances = [...extraWindowInstancesRef.current, { id: instanceId, windowKindId, title }];
                extraWindowInstancesRef.current = nextExtraInstances;
                dispatch({ type: "SET_EXTRA_WINDOW_INSTANCES", value: nextExtraInstances });
                void refreshUi(session, { kind: "full" }, nextExtraInstances).catch((error: unknown) => reportRefreshFault(session.pluginId, error));
                dispatch({
                  type: "SET_SHELL_LAYOUT",
                  value: (current) => {
                    const base =
                      current ??
                      resolveFrameworkLayoutSeed(session.app.defaultLayout, withLocalizedWindowKindLabels(session.app.windowKinds), appLabelsOverlay, uiTerminology, uiLocale).modeLayout;
                    const incoming = { kind: "window" as const, windowKindId, instanceId };
                    const stackPath = stackPathOf(base, windowId);
                    return dropWindow(base, incoming, stackPath === null ? { kind: "rootSplit", side: "right" } : { kind: "split", stackPath, side: "right" });
                  },
                });
                dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: instanceId });
                noteShellCommand("shell.windowOpenInNewWindow", shellLabelTextV1("ui.shellCommand.windowOpenInNewWindow"), {
                  windowId,
                  windowKindId,
                  instanceId,
                });
              }}
            />
          </App>
          </ShellFaultBoundary>
        </div>
      </div>
    );
    return <Canvas>{body}</Canvas>;
  }, [initialExampleReady, activeWindowId, appLabelsOverlay, effectiveModeLayout, error, sessionFault, handleActiveWindowChange, handleModeLayoutChange, handleTemplateDrop, loadedPlugins, mobile, modeWindows, navigateShellUri, noteShellCommand, onAction, panel, pluginSupervisorById, primaryPluginId, refreshUi, reloadPlugin, session, notFoundPath, hostMode, uiLocale, uiTerminology, updateSpacePanel, updateSpacePanelFrom, admitProgramRetirementRef, requestCloseDocument, dispatch, uninstallPlugin, localCatalog, currentDocumentRuntimeKey, openKeptFile, statuses, mountedWindowOwnersRef]);
  return { canvas };
}
