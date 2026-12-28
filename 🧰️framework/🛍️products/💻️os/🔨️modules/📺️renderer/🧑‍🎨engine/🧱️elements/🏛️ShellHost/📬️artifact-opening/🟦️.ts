import { useCallback, useMemo, useRef } from "../../⚛️react-port/🟦️.ts";
import { supersedeGateV1 } from "../../🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts";
import type { DefaultAppsHostApi } from "../../📌️ChromePanels/📱️settings-defaults-and-conflicts/🟦️.tsx";
import type { ShellCoreAfterDirectoryLaneAndLayout } from "../📐️layout-hotkeys/🟦️.ts";
import { useCatalogState } from "./🔶️catalog/🟦️.ts";
import { useOpenArtifactAppState } from "./🔸️open-artifact-app/🟦️.ts";
import { useOpenEntriesState } from "./🟠️open-entries/🟦️.ts";

export type ShellCoreAfterArtifactOpening = ShellCoreAfterDirectoryLaneAndLayout & ReturnType<typeof useArtifactOpening>;
/**
 * 📂️ Opens artifacts with an app and keeps the session aware of the app router and its conflicts.
 *
 * 📖️ Seeds the Conflicts panel with this session's authoritative roster on session start/switch
 * (`AppCommand::ReadConflicts`, contract freeze §C8/§C9) — otherwise the panel would only ever
 * show conflicts a later `setMergePolicy`/`resolveConflict` reply happened to carry, staying empty
 * across a reload even when the guest already holds `Open` conflicts. Reads
 * `loadedPluginsRef.current` rather than depending on `loadedPlugins` so a plugin hot-swap that
 * leaves the session's pluginId in place doesn't re-fire this on every unrelated roster change.
 */
export function useArtifactOpening(core: ShellCoreAfterDirectoryLaneAndLayout) {
  const mayReplace = useCallback(() => supersedeGateV1(core.sessionRef).allow(), [core.sessionRef]);
  const { openingPreferences, shellStateRef, captureEffectOwner, captureDialogOrigin, isCurrentEffectOwner, loadedPluginsRef, installPlugin, publishPreparedArtifactOpening, loadedPlugins, openResolvedArtifactRef, spaceArtifactCreationOwnersRef, openDocumentSessionsRef, setSpaceArtifactCreationUi, resolveArtifactOpeningWithActivationRef, openDocument, closeDocument, retireDocumentAttachment, openReadySpaceArtifactCreationRef, appRouter, knownDialects, pinnedAppFor, pluginLabelById, uiLocale, dispatchSetDefaultApp, dispatchClearDefaultApp, shellState, selectedConflictId, dispatch, dispatchResolveConflict, session, pluginSupervisorByIdRef, showTransientNoticeRef, applyRemoteMergeRef, routerFaultByPluginId, dispatchSetMergePolicy } = useCatalogState({ core });
  const { openArtifactWithAppRef, openReadySpaceArtifactCreation, defaultAppsHost: defaultAppsHostWithoutOpenWith, conflictsHost, conflictsHostRef } = useOpenArtifactAppState({ mayReplace, shellStateRef, captureEffectOwner, captureDialogOrigin, isCurrentEffectOwner, loadedPluginsRef, installPlugin, publishPreparedArtifactOpening, loadedPlugins, openResolvedArtifactRef, spaceArtifactCreationOwnersRef, openDocumentSessionsRef, setSpaceArtifactCreationUi, resolveArtifactOpeningWithActivationRef, openDocument, closeDocument, retireDocumentAttachment, openReadySpaceArtifactCreationRef, appRouter, knownDialects, pinnedAppFor, pluginLabelById, uiLocale, dispatchSetDefaultApp, dispatchClearDefaultApp, shellState, selectedConflictId, dispatch, dispatchResolveConflict });
  const { openWithEntries, hasOpenArtifactSurfaces } = useOpenEntriesState({ session, loadedPluginsRef, dispatch, pluginSupervisorByIdRef, appRouter, loadedPlugins, pinnedAppFor, pluginLabelById, core, showTransientNoticeRef, applyRemoteMergeRef });
  const defaultAppsHost = useMemo((): DefaultAppsHostApi => ({
    ...defaultAppsHostWithoutOpenWith,
    openWith: session && openWithEntries
      ? { dialect: session.app.dialect, entries: openWithEntries, focusRole: core.openWithFocusRole, open: (app, role) => void openArtifactWithAppRef(app, session.app.dialect, role) }
      : undefined,
  }), [defaultAppsHostWithoutOpenWith, session, openWithEntries, core.openWithFocusRole, openArtifactWithAppRef]);
  const defaultAppsHostRef = useRef(defaultAppsHost);
  defaultAppsHostRef.current = defaultAppsHost;
  return {
    openingPreferences, appRouter, routerFaultByPluginId, dispatchSetDefaultApp, dispatchClearDefaultApp, dispatchSetMergePolicy,
    openArtifactWithAppRef, openReadySpaceArtifactCreation, defaultAppsHost, defaultAppsHostRef, conflictsHost,
    conflictsHostRef, openWithEntries, hasOpenArtifactSurfaces, dispatchResolveConflict
  };
}
