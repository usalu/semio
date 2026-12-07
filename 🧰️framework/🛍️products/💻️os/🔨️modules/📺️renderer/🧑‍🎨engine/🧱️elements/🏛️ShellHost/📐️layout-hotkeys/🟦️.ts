import type { ShellCoreAfterTutorialOrchestration } from "../🎥️tutorial-orchestration/🟦️.ts";
import { useScopeState } from "./🔶️scope/🟦️.ts";
import { useApplyNamedLayoutState } from "./🔸️apply-named-layout/🟦️.ts";
import { useHandleTemplateDropState } from "./🟠️handle-template-drop/🟦️.ts";

export type ShellCoreAfterDirectoryLaneAndLayout = ShellCoreAfterTutorialOrchestration & ReturnType<typeof useDirectoryLaneAndLayout>;
export function useDirectoryLaneAndLayout(core: ShellCoreAfterTutorialOrchestration) {
  const { canGoForward, goForward, uiKeybindingOverrides, canGoUp, goUp, dispatch, session, appLabelsOverlay, uiTerminology, uiLocale, extraWindowInstancesRef, extraWindowCounterRef, refreshUi, reportRefreshFault, sessionRef, loadedPluginsRef, openDocumentSessionsRef, sharedSpaceAccessRef, showTransientNoticeRef, uiLocaleRef, switchToPluginApp, switchSpawnedRole, focusedSpawnedId } = useScopeState({ core });
  const { applyNamedLayout, applyModeChange, switchToSessionRole } = useApplyNamedLayoutState({ core, canGoForward, goForward, uiKeybindingOverrides, canGoUp, goUp, dispatch, session, appLabelsOverlay, uiTerminology, uiLocale, extraWindowInstancesRef, extraWindowCounterRef, refreshUi, reportRefreshFault, sessionRef, loadedPluginsRef, openDocumentSessionsRef, sharedSpaceAccessRef, showTransientNoticeRef, uiLocaleRef, switchToPluginApp, switchSpawnedRole, focusedSpawnedId });
  const { handleTemplateDrop, displayHostRef, displayHost } = useHandleTemplateDropState(core, applyNamedLayout);
  return { applyModeChange, switchToSessionRole, handleTemplateDrop, displayHostRef, displayHost };
}
