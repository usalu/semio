/** 🔶️ The brand phase of usePanelHosting. */
import { useAfterInitialExampleV1, useInitialExampleReadiness } from "../../../🐚️Shell/🎬️initial-example/🟦️.ts";
import { useCallback, useEffect, useMemo, useRef } from "../../../⚛️react-port/🟦️.ts";
import { lastDocumentStoresV1 } from "../../🗂️local-documents/🟦️.ts";
import { mobileSheetVisibilityV1 } from "../📱️sheet-visibility/🟦️.ts";
import { useStartupRecallV1 } from "../../🗂️local-documents/🟦️.tsx";
import { browserOnlyShellV1 } from "../../🗃️browser-documents/🟦️.ts";
import { SET_ACTIVE_TOOL_ACTION_ID } from "@semio-tech/framework";
import { navbarCenteredClusterClassName, navbarIconLabelsClassName, navbarLogoTitleClassName } from "@semio-tech/ui/modules/chrome-class-names";
import { type Anchor, Icon, type IconName, findPanelTabNode, navbarFillItem, type NavbarItem, PanelChromeTabBar, SemioLogo, SharedBorderRow, SharedBorderRowCell, ShellBrandLogo, ResponsiveLabel, shellChromeTitleClassName, Toggle } from "@semio-tech/ui-react";
import { bootsExampleV1, namedBootExampleV1, resolveBootExampleId } from "../../../🐚️Shell/🔒️boot-and-locks/🟦️.ts";
import { localFolderBootRestoresV1, readLocalFolderBindingsV1 } from "../../📎️local-folders/🟦️.tsx";
import { keptShownExampleV1, readShownExampleV1, writeShownExampleV1 } from "../../🖼️shown-example/🟦️.ts";
import { staticSiteV1 } from "../../../🛠️ShellHelpers/🧊️static-site/🟦️.ts";
import { appBreadcrumb, resolveAppBreadcrumb } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { toolLeafInactiveRepress, toolPanelTreeContentRevision } from "../../../🛠️ShellHelpers/🎛️command-registry/🟦️.tsx";
import { duePanelBodiesV1, shownPanelTabIdsV1 } from "../../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import { shellLabelTextV1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🆔️action-ids/🟦️.ts";
import { activeModeChip, surfaceRoleChipText, viewerReadOnlyNoticeText } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import type { ShellCoreAfterDockAssembly } from "../../🏗️dock-assembly/🟦️.ts";
import { setLocale } from "@semio-tech/framework/config/mutations";
import { ShellLanguageSwitchV1 } from "../../../🌐️LanguageSwitch/🟦️.tsx";
import { usePanelSelectionPropsV1 } from "../🗂️panel-selection/🟦️.ts";

/** 🔷 Builds brand, localDocumentOwnerRegistry, hostMode, mobile of usePanelHosting. */
export function useBrandState({ core }: { readonly core: ShellCoreAfterDockAssembly }) {
  const {
    localDataDir, scope, brand, navbarTrailingItems, commitUiPreferenceRef, localDocumentOwnerRegistry, hostMode, mobile, locks, defaults, dispatch, loadedPlugins, session,
    instanceFault, localPrograms, uiLocale, uiTerminology, landingAppId, hostAppId, hostControllerId, spacePrograms,
    windowUiByWindowId, windowEngagementsByWindowId, windowMeasuresByWindowId, appLabelsOverlay,
    spawnedWindowActivityByWindowId, spawnedWindowFaults, spawnedWindowEngagements, spawnedWindowMeasures,
    actionPaneFoldedByWindowId, actionPaneExpandedByWindowId, actionPaneStagedArgsByKey, activeUtilityByWindowId,
    activeToolId, panels, panelPathMemory, treeOpenStates, activeWindowId, shellLayout, activeExampleId, mobilePanelPath,
    mobilePanelVisible, extraWindowInstances, windowTitlesById, windowIconsById, world3dWindowViewRegistry,
    primaryWorld3dOwner, world3dWindowViews, dropForRetiredInstance, sessionRef, windowTreeContext,
    builtNodeStoreCacheRef, builtNodeStoreFor, browserActorUiVersion, panel, activeSpawnedEntry, activeSpawnedApp,
    focusedProgram, focusedApp, focusedSpawnedId, focusedToolMeasuresByToolId, timeTravelIndicator, registerRevision,
    utilityGenerationFor, toolGeneration, effectiveModeLayoutRef, mountedWindowIdsRef, unmountedSkippedWindowBodiesRef,
    refreshUi, spawnProgram, autoAttachLocalFolder, onAction, noteShellCommand, onActionStable, onIntentStable, onBrowserActorIntent,
    currentDocumentRuntimeKey, currentLocalDocumentOwner, currentBrowserActorUi, selectedSpaceArtifactKinds,
    focusedPluginManifest, exampleOptions, dispatchActiveExample, exampleSelectElement, modeSwitcherElement, mobileModeMenuElement,
    roleSwitcherElement, resolvedCommands, onCommand, dock, mobilePanelTabs, introductionUtilityId,
    introductionActionWindowSegment, introductionUtilityWindowId, introductionMeasureWindowId, panelActivePaths, shownPanelTabIdsRef, heldPanelBodiesRef
  } = core;
  const shownPanelTabIds = shownPanelTabIdsV1(
    mobile
      ? [{ visible: mobilePanelVisible, tabs: mobilePanelTabs, path: mobilePanelPath }]
      : (Object.keys(dock.anchors) as Anchor[]).map((anchor) => ({ visible: panels[anchor].visible, tabs: dock.anchors[anchor], path: panelActivePaths[anchor] })),
  );
  shownPanelTabIdsRef.current = shownPanelTabIds;
  const shownPanelKey = [...shownPanelTabIds].sort().join("|");
  useEffect(() => {
    const live = sessionRef.current;
    const due = duePanelBodiesV1(shownPanelTabIdsRef.current ?? new Set<string>(), heldPanelBodiesRef.current);
    if (!live || due.length === 0) return;
    void refreshUi(live, { kind: "partial", panelBodies: [...due] }).catch((error) => {
      if (!dropForRetiredInstance(live, "panel reveal refresh", error)) console.error("[os-shell] panel reveal refresh failed", error);
    });
  }, [shownPanelKey, refreshUi, dropForRetiredInstance]);
  const mobilePanel = useMemo(() => {
    if (mobilePanelTabs.length === 0) return undefined;
    return {
      ...mobileSheetVisibilityV1(mobilePanelVisible, dispatch),
      tabs: mobilePanelTabs,
      activeTabPath: mobilePanelPath,
      onActiveTabPathChange: (path: readonly string[]) => {
        const inactiveRepress = toolLeafInactiveRepress(mobilePanelPath, path, activeToolId ?? null);
        if (inactiveRepress && focusedApp && focusedProgram) {
          path = inactiveRepress.path;
          void onAction({ controllerId: focusedApp.controllerId, action: SET_ACTIVE_TOOL_ACTION_ID, targetProgram: focusedProgram, args: { toolId: inactiveRepress.toolId, expectedGeneration: toolGeneration() } });
        }
        dispatch({ type: "SET_MOBILE_PANEL_PATH", value: path });
        const tabId = path[path.length - 1];
        if (tabId && hostMode && session && session.app.id === hostAppId && findPanelTabNode(mobilePanelTabs, path)?.kind === "leaf") {
          onAction({ controllerId: session.app.controllerId, action: "setActivePanelTab", args: { tabId } });
        }
      },
      pathMemory: panelPathMemory,
      onPathMemoryChange: (value: Readonly<Record<string, string>>) => dispatch({ type: "SET_PANEL_PATH_MEMORY", value }),
      treeOpenStates,
      onTreeOpenStateChange: (id: string, open: boolean) => dispatch({ type: "SET_TREE_OPEN_STATE", id, open }),
      treeContentRevision: toolPanelTreeContentRevision(activeToolId, focusedToolMeasuresByToolId, actionPaneStagedArgsByKey),
    };
  }, [mobilePanelVisible, mobilePanelPath, mobilePanelTabs, onAction, panelPathMemory, session, hostMode, treeOpenStates, hostAppId, activeToolId, focusedApp, focusedProgram, toolGeneration, focusedToolMeasuresByToolId, actionPaneStagedArgsByKey]);

  useEffect(() => {
    if (exampleOptions.length === 0) return;
    dispatch({ type: "SET_ACTIVE_EXAMPLE_ID", value: (current) => (!current || exampleOptions.some((option) => option.id === current) ? current : "") });
  }, [exampleOptions, session?.app.id, session?.pluginId]);

  const keptExampleRef = useRef<string | null | undefined>(undefined);
  if (keptExampleRef.current === undefined && session) keptExampleRef.current = keptShownExampleV1(lastDocumentStoresV1(scope), scope.storage, session.pluginId, session.app.id);
  const namedProgramRef = useRef("");
  const openedExample = namedBootExampleV1(hostMode, session?.documentInitialized === true, staticSiteV1(), defaults.documentExampleId, exampleOptions, keptExampleRef.current ?? null);
  useEffect(() => {
    const program = session ? `${session.pluginId}:${session.app.id}` : "";
    if (!openedExample || namedProgramRef.current === program) return;
    namedProgramRef.current = program;
    dispatch({ type: "SET_ACTIVE_EXAMPLE_ID", value: (current) => current || openedExample });
  }, [openedExample, session?.pluginId, session?.app.id, dispatch]);

  const initialExampleReady = useInitialExampleReadiness(session ? `${session.pluginId}:${session.instanceId}` : null,bootsExampleV1(hostMode,session?.documentInitialized === true,staticSiteV1()),useCallback(() => {
    if (!session || !focusedPluginManifest || !focusedApp || !focusedProgram) return;
    if (exampleOptions.length === 0) return Promise.resolve();
    if (!locks.exampleId && localFolderBootRestoresV1(localDataDir, readLocalFolderBindingsV1(scope.storage), { pluginId: session.pluginId, appId: session.app.id })) {
      dispatch({ type: "SET_ACTIVE_EXAMPLE_ID", value: readShownExampleV1(scope.storage, session.pluginId, session.app.id, exampleOptions) });
      return Promise.resolve();
    }
    const exampleId = resolveBootExampleId(activeExampleId,exampleOptions,defaults.exampleId);
    return dispatchActiveExample(exampleId);
  },[session,focusedPluginManifest,focusedApp,focusedProgram,exampleOptions,activeExampleId,defaults.exampleId,dispatchActiveExample,locks.exampleId,localDataDir,scope.storage,dispatch]),useCallback(async () => {
    if (session) await refreshUi(session,{ kind: "full" });
  },[session,refreshUi]));

  useStartupRecallV1({scope,tabOnly:scope.ownsPage,owner:session ? {pluginId:session.pluginId,appId:session.app.id,instanceId:session.instanceId} : null,ready:initialExampleReady && scope.ownsPage && browserOnlyShellV1({hostMode,hubConfigured:false,dataDir:localDataDir,storage:true}),locked:Boolean(locks.exampleId) || (scope.ownsPage && new URLSearchParams(window.location.search).has("example")),edited:core.documentEdited || core.guestRecovery !== null,openIds:[...core.openDocumentSessionsRef.current.values()].map(entry => entry.documentId),documents:core.localCatalog.documents,openFile:async (document, signal) => { if (await core.openKeptFile(document, signal) && keptExampleRef.current) dispatch({ type: "SET_ACTIVE_EXAMPLE_ID", value: keptExampleRef.current }); }});

  useAfterInitialExampleV1(initialExampleReady, autoAttachLocalFolder);
  useEffect(() => {
    if (session && initialExampleReady && !hostMode) writeShownExampleV1(scope.storage, session.pluginId, session.app.id, activeExampleId);
  }, [activeExampleId, initialExampleReady, hostMode, session?.pluginId, session?.app.id, scope.storage]);

  const exampleLoadingProgram = session && !initialExampleReady ? `${session.pluginId}:${session.instanceId}` : null;
  useEffect(() => core.setExampleLoadingProgram(exampleLoadingProgram), [exampleLoadingProgram]);

  //#region 🎛️PanelTabBarHosting — `buildPanelSelectionProps` is the single source of an anchor's tab
  const closePeerRightDockAnchors = useCallback((except: Anchor) => {
    for (const peer of ["top-right", "bottom-right", "right-middle"] as const) {
      if (peer !== except) dispatch({ type: "SET_PANEL_VISIBLE", anchor: peer, value: false });
    }
  }, []);
  const buildPanelSelectionProps = usePanelSelectionPropsV1(
    { anchors: dock.anchors, panels, activePaths: panelActivePaths, pathMemory: panelPathMemory },
    {
      onVisibleChange: (anchor, value) => {
        if (value && (anchor === "top-right" || anchor === "bottom-right" || anchor === "right-middle")) closePeerRightDockAnchors(anchor);
        dispatch({ type: "SET_PANEL_VISIBLE", anchor, value });
        noteShellCommand("shell.panelToggle", shellLabelTextV1("ui.shellCommand.panelToggle"), { anchor, visible: value });
      },
      onActiveTabPathChange: (anchor, path) => {
        const previous = panelActivePaths[anchor] ?? [];
        const inactiveRepress = toolLeafInactiveRepress(previous, path, activeToolId ?? null);
        if (inactiveRepress && focusedApp && focusedProgram) {
          path = inactiveRepress.path;
          void onAction({ controllerId: focusedApp.controllerId, action: SET_ACTIVE_TOOL_ACTION_ID, targetProgram: focusedProgram, args: { toolId: inactiveRepress.toolId, expectedGeneration: toolGeneration() } });
        }
        const pathChanged = previous.join("/") !== path.join("/");
        dispatch({ type: "SET_PANEL_PATH", anchor, value: path });
        if (anchor === "bottom-middle" && panels[anchor].path[1] !== path[1]) {
          dispatch({ type: "SET_COMMAND_EXPANDED", value: null });
        }
        const tabId = path[path.length - 1];
        if (tabId && hostMode && session && session.app.id === hostAppId && findPanelTabNode(dock.anchors[anchor], path)?.kind === "leaf") {
          onAction({ controllerId: session.app.controllerId, action: "setActivePanelTab", args: { tabId } });
        }
        if (pathChanged && tabId) noteShellCommand("shell.panelTab", shellLabelTextV1("ui.shellCommand.panelTab"), { anchor, tabId });
      },
      onPathMemoryChange: (value) => dispatch({ type: "SET_PANEL_PATH_MEMORY", value }),
    },
  );
  //#endregion 🎛️PanelTabBarHosting

  const navbarItems = useMemo((): NavbarItem[] => {
    if (!session || !focusedApp) return [];
    const modeChip = activeModeChip(focusedApp, session.viewState.activeModeId ?? focusedApp.modes[0]?.id ?? "", appLabelsOverlay, uiTerminology, uiLocale);
    const roleModeId = focusedApp.role === "editor" ? "edit" : "view";
    const brandCells = (
      <>
        <SharedBorderRowCell className="gap-single py-0">
          {brand?.logoSvg ? <ShellBrandLogo svg={brand.logoSvg} className="size-workbench shrink-0" /> : <SemioLogo className="size-workbench shrink-0" />}
          <span data-slot="app-name" className={mobile ? shellChromeTitleClassName : `${shellChromeTitleClassName} ${navbarLogoTitleClassName}`}>
            <ResponsiveLabel full={brand?.windowTitle ?? appBreadcrumb(resolveAppBreadcrumb(focusedApp, uiTerminology, uiLocale).slice(mobile ? -1 : 0))} short={brand?.shortWindowTitle} />
          </span>
        </SharedBorderRowCell>
        {!roleSwitcherElement && (
          <SharedBorderRowCell as="span" data-slot="surface-role-chip" data-role={focusedApp.role} data-app-id={focusedApp.id} title={focusedApp.role === "viewer" ? viewerReadOnlyNoticeText(uiLocale) : undefined} className="shrink-0 py-0 text-xs text-muted-foreground">
            {surfaceRoleChipText(focusedApp.role, uiLocale)}
          </SharedBorderRowCell>
        )}
        {modeChip && modeChip.id !== roleModeId && (
          <SharedBorderRowCell as="span" data-slot="surface-mode-chip" data-mode={modeChip.id} aria-label={modeChip.ariaLabel} role="note" className="shrink-0 gap-single py-0 text-xs text-muted-foreground">
            <Icon icon={modeChip.iconId as IconName} size="small" />
            {modeChip.text}
          </SharedBorderRowCell>
        )}
      </>
    );
    const showExampleSelect = exampleOptions.length > 0 && !locks.exampleId && (!hostMode || focusedApp?.id !== landingAppId);
    const languageSwitchItem: NavbarItem = { key: "languageSwitch", content: <ShellLanguageSwitchV1 locale={uiLocale} mobile={mobile} locked={Boolean(locks.locale)} onChange={(value) => commitUiPreferenceRef.current(setLocale(value))} /> };
    if (mobile) {
      return [
        {
          key: "logoAndTitle",
          className: "min-w-11 shrink overflow-hidden",
          content: <SharedBorderRow framed={false} className="h-full">{brandCells}</SharedBorderRow>,
        },
        ...(mobileModeMenuElement || roleSwitcherElement ? [{
          key: "mobileModesAndRoles",
          content: <SharedBorderRow framed={false} className="h-full">{mobileModeMenuElement}{roleSwitcherElement}</SharedBorderRow>,
        }] : []),
        navbarFillItem("navbarTrailingFill"),
        {
          key: "mobilePanelToggle",
          content: <Toggle id="ui.mobilePanel.toggle" pressed={mobilePanelVisible} onPressedChange={(value) => dispatch({ type: "SET_MOBILE_PANEL_VISIBLE", value })} icon="panel-left" className={`${navbarIconLabelsClassName} [&_button]:min-h-11 [&_button]:min-w-11`} />,
        },
        languageSwitchItem,
        ...(navbarTrailingItems ?? []),
      ];
    }
    return [
      { key: "topLeftPanelTabs", content: <PanelChromeTabBar anchor="top-left" className={navbarIconLabelsClassName} {...buildPanelSelectionProps("top-left")} /> },
      navbarFillItem("navbarTrailingFill"),
      { key: "topRightPanelTabs", content: <PanelChromeTabBar anchor="top-right" className={navbarIconLabelsClassName} {...buildPanelSelectionProps("top-right")} /> },
      {
        key: "center",
        centered: true,
        content: (
          <SharedBorderRow framed={false} className={`h-full ${navbarCenteredClusterClassName}`}>
            {brandCells}
            {showExampleSelect && exampleSelectElement}
            {modeSwitcherElement}
            {roleSwitcherElement}
            <PanelChromeTabBar anchor="top-middle" className={navbarIconLabelsClassName} {...buildPanelSelectionProps("top-middle")} />
          </SharedBorderRow>
        ),
      },
      languageSwitchItem,
      ...(navbarTrailingItems ?? []),
    ];
  }, [brand, commitUiPreferenceRef, locks.locale, navbarTrailingItems, buildPanelSelectionProps, exampleOptions, exampleSelectElement, locks.exampleId, mobile, mobilePanelVisible, modeSwitcherElement, mobileModeMenuElement, roleSwitcherElement, session, focusedApp, appLabelsOverlay, uiLocale, uiTerminology, hostMode, landingAppId]);
  return { session, appLabelsOverlay, uiTerminology, uiLocale, onAction, dispatch, resolvedCommands, mobile, onCommand, hostMode, panel, spacePrograms, loadedPlugins, spawnProgram, hostControllerId, activeWindowId, actionPaneExpandedByWindowId, actionPaneStagedArgsByKey, activeUtilityByWindowId, introductionActionWindowSegment, actionPaneFoldedByWindowId, introductionUtilityWindowId, introductionMeasureWindowId, activeSpawnedEntry, activeSpawnedApp, focusedSpawnedId, localDocumentOwnerRegistry, world3dWindowViewRegistry, spawnedWindowEngagements, spawnedWindowMeasures, onActionStable, utilityGenerationFor, spawnedWindowActivityByWindowId, builtNodeStoreCacheRef, windowIconsById, timeTravelIndicator, introductionUtilityId, localPrograms, selectedSpaceArtifactKinds, onIntentStable, spawnedWindowFaults, currentBrowserActorUi, builtNodeStoreFor, windowMeasuresByWindowId, windowEngagementsByWindowId, windowTitlesById, windowUiByWindowId, primaryWorld3dOwner, world3dWindowViews, instanceFault, windowTreeContext, currentLocalDocumentOwner, currentDocumentRuntimeKey, onBrowserActorIntent, extraWindowInstances, registerRevision, browserActorUiVersion, shellLayout, effectiveModeLayoutRef, mountedWindowIdsRef, sessionRef, unmountedSkippedWindowBodiesRef, refreshUi, dropForRetiredInstance, noteShellCommand, mobilePanel, initialExampleReady, buildPanelSelectionProps, navbarItems };
}
