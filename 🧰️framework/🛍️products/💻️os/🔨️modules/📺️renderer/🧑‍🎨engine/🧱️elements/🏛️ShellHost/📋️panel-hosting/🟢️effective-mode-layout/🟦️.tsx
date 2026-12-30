/** 🟢️ The effective mode layout phase of usePanelHosting. */
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef } from "../../../⚛️react-port/🟦️.ts";
import { windowLayoutWindowIdsV1 } from "@semio-tech/framework";
import { reconcileWindowMountsV1 } from "../../⌨️window-scope/mount.ts";
import type { WindowLayoutNode } from "@semio-tech/ui-layout";
import { LAYOUT_CHANGE_SETTLE_MS, classifyWindowLayoutChange, resolveFrameworkLayoutSeed } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { shellLabelTextV1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🆔️action-ids/🟦️.ts";
import { spawnedShellLayoutToGuestV1, spawnedWindowKindOfInstanceV1 } from "../../🪟️spawned-program/🟦️.ts";
import type { ShellCoreAfterDockAssembly } from "../../🏗️dock-assembly/🟦️.ts";
import { partitionSessionWindows, sessionWindowInstances } from "../../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import { withLocalizedWindowKindLabels } from "../../🧱️built-node-stores/🟦️.ts";
import type { useBrandState } from "../🔶️brand/🟦️.tsx";

/** 🔵 Builds effectiveModeLayout, handleActiveWindowChange, layoutChangeSettleTimeoutRef, layoutChangeClassificationRef of usePanelHosting. */
export function useEffectiveModeLayoutState({ shellLayout, session, extraWindowInstances, appLabelsOverlay, uiTerminology, uiLocale, effectiveModeLayoutRef, mountedWindowIdsRef, sessionRef, unmountedSkippedWindowBodiesRef, refreshUi, dropForRetiredInstance, dispatch, noteShellCommand, activeSpawnedEntry, activeSpawnedApp, spawnedWorkspacesRef, mountedWindowOwnersRef }: Pick<ReturnType<typeof useBrandState>, "shellLayout" | "session" | "extraWindowInstances" | "appLabelsOverlay" | "uiTerminology" | "uiLocale" | "effectiveModeLayoutRef" | "mountedWindowIdsRef" | "sessionRef" | "unmountedSkippedWindowBodiesRef" | "refreshUi" | "dropForRetiredInstance" | "dispatch" | "noteShellCommand" | "activeSpawnedEntry" | "activeSpawnedApp"> & Pick<ShellCoreAfterDockAssembly, "spawnedWorkspacesRef" | "mountedWindowOwnersRef">) {
  const effectiveModeLayout = useMemo(
    () =>
      shellLayout ??
      (session ? resolveFrameworkLayoutSeed(session.app.defaultLayout, withLocalizedWindowKindLabels(session.app.windowKinds), appLabelsOverlay, uiTerminology, uiLocale).modeLayout : { kind: "stack" as const, children: [] }),
    [appLabelsOverlay, session, shellLayout, uiTerminology, uiLocale],
  );
  effectiveModeLayoutRef.current = effectiveModeLayout;
  const mountedWindowIds = useMemo(() => windowLayoutWindowIdsV1(effectiveModeLayout), [effectiveModeLayout]);
  mountedWindowIdsRef.current = mountedWindowIds;
  useLayoutEffect(() => {
    mountedWindowOwnersRef.current = reconcileWindowMountsV1(mountedWindowOwnersRef.current, mountedWindowIds);
  }, [mountedWindowIds, mountedWindowOwnersRef]);
  const lastTopologyRef = useRef<{ readonly owner: string; readonly mounted: ReadonlySet<string> } | null>(null);
  useEffect(() => {
    const live = sessionRef.current;
    if (!live || activeSpawnedEntry) {
      lastTopologyRef.current = null;
      return;
    }
    const mounted = mountedWindowIdsRef.current;
    const owner = `${live.pluginId}:${live.app.id}:${live.instanceId}`;
    const previous = lastTopologyRef.current;
    lastTopologyRef.current = { owner, mounted };
    const topologyChanged = previous?.owner === owner && (previous.mounted.size !== mounted.size || [...previous.mounted].some((id) => !mounted.has(id)));
    const skipped = unmountedSkippedWindowBodiesRef.current;
    const windowBodies = new Set([...skipped].filter(([windowId]) => mounted.has(windowId)).map(([, bodyKey]) => bodyKey));
    if (topologyChanged) {
      const { fetched } = partitionSessionWindows(sessionWindowInstances(live.app, extraWindowInstances), mounted);
      for (const window of fetched) windowBodies.add(window.bodyKey);
    }
    if (windowBodies.size === 0) return;
    unmountedSkippedWindowBodiesRef.current = new Map([...skipped].filter(([windowId]) => !mounted.has(windowId)));
    void refreshUi(live, { kind: "partial", windowBodies: [...windowBodies] }).catch((error) => {
      if (!dropForRetiredInstance(live, "window topology refresh", error)) console.error("[os-shell] window topology refresh failed", error);
    });
  }, [dropForRetiredInstance, effectiveModeLayout, extraWindowInstances, refreshUi, activeSpawnedEntry]);

  const notedWindowRef = useRef<string | null>(null);
  const handleActiveWindowChange = useCallback(
    (value: string | null) => {
      if (activeSpawnedEntry) {
        const workspace = spawnedWorkspacesRef.current.read(activeSpawnedEntry);
        if (!workspace) return;
        const guest = value === null ? null : spawnedWindowKindOfInstanceV1(value, [activeSpawnedEntry.id]);
        if (value !== null && (guest === null || !workspace.windows.some(window => window.id === guest))) return;
        spawnedWorkspacesRef.current.replace(activeSpawnedEntry, workspace.generation, workspace.layout, guest, workspace.nextWindowOrdinal);
      }
      dispatch({ type: "SET_ACTIVE_WINDOW_ID", value });
      const noted = value && `${sessionRef.current?.instanceId}:${value}`;
      if (!noted || noted === notedWindowRef.current) return;
      notedWindowRef.current = noted;
      noteShellCommand("shell.windowActivate", shellLabelTextV1("ui.shellCommand.windowActivate"), { windowId: value });
    },
    [noteShellCommand, activeSpawnedEntry, spawnedWorkspacesRef, sessionRef],
  );

  const layoutChangeSettleTimeoutRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const layoutChangeClassificationRef = useRef<"resize" | "rearrange" | null>(null);
  const layoutChangePreviousRef = useRef<WindowLayoutNode | null>(effectiveModeLayout);
  useEffect(() => {
    layoutChangePreviousRef.current = effectiveModeLayout;
  }, [effectiveModeLayout]);
  useEffect(
    () => () => {
      if (layoutChangeSettleTimeoutRef.current) clearTimeout(layoutChangeSettleTimeoutRef.current);
    },
    [],
  );
  const handleModeLayoutChange = useCallback(
    (value: WindowLayoutNode) => {
      if (activeSpawnedEntry && activeSpawnedApp) {
        const workspace = spawnedWorkspacesRef.current.read(activeSpawnedEntry);
        if (!workspace) return;
        const guestLayout = spawnedShellLayoutToGuestV1(activeSpawnedEntry.id, value, activeSpawnedApp.windowKinds);
        if (!guestLayout) return;
        const mounted = windowLayoutWindowIdsV1(guestLayout);
        const active = workspace.activeWindowId !== null && mounted.has(workspace.activeWindowId) ? workspace.activeWindowId : null;
        spawnedWorkspacesRef.current.replace(activeSpawnedEntry, workspace.generation, guestLayout, active, workspace.nextWindowOrdinal);
      }
      const nextMounted = windowLayoutWindowIdsV1(value);
      effectiveModeLayoutRef.current = value;
      mountedWindowIdsRef.current = nextMounted;
      mountedWindowOwnersRef.current = reconcileWindowMountsV1(mountedWindowOwnersRef.current, nextMounted);
      dispatch({ type: "SET_SHELL_LAYOUT", value });
      const classification = classifyWindowLayoutChange(layoutChangePreviousRef.current, value);
      layoutChangePreviousRef.current = value;
      if (classification) layoutChangeClassificationRef.current = classification;
      if (layoutChangeSettleTimeoutRef.current) clearTimeout(layoutChangeSettleTimeoutRef.current);
      layoutChangeSettleTimeoutRef.current = setTimeout(() => {
        layoutChangeSettleTimeoutRef.current = null;
        const finalClassification = layoutChangeClassificationRef.current;
        layoutChangeClassificationRef.current = null;
        if (finalClassification === "resize") noteShellCommand("shell.windowResize", shellLabelTextV1("ui.shellCommand.windowResize"));
        else if (finalClassification === "rearrange") noteShellCommand("shell.windowMove", shellLabelTextV1("ui.shellCommand.windowMove"));
      }, LAYOUT_CHANGE_SETTLE_MS);
    },
    [noteShellCommand, activeSpawnedEntry, activeSpawnedApp, spawnedWorkspacesRef, effectiveModeLayoutRef, mountedWindowIdsRef, mountedWindowOwnersRef],
  );
  return { effectiveModeLayout, mountedWindowIds, handleActiveWindowChange, handleModeLayoutChange };
}
