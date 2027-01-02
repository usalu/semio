/** 🔶️ The scope phase of useCommandBar. */
import { useCallback, useLayoutEffect, useMemo, useRef, useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { type AppDefinition, type AppRole, documentActivationLabel, examplesForApp, type LocalizedLabel, openExampleAfterActivation, resolveWindowActions } from "@semio-tech/framework";
import { inputRefusalNoticeTextV1 } from "../../🎯️input-ledger/🟦️.ts";
import { MODE_STEP_CONTROL_IDS, SURFACE_ROLE_CONTROL_IDS, SURFACE_ROLE_ORDER, roleButtonDisabledV1, surfaceRoleAppsV1 } from "../../🔀️surface-switch/🟦️.ts";
import { programHistoryKeyV1, spawnedWindowInstanceIdV1 } from "../../🪟️spawned-program/🟦️.ts";
import { ButtonGroup, ButtonGroupItem, cn, ariaKeyshortcutsText, type IconName, interactiveActiveFillClass } from "@semio-tech/ui-react";
import { ShownDocumentPickerV1 } from "../../🪪️shown-document/🟦️.tsx";
import { offersNewDocumentV1 } from "../../🆕️new-document/🟦️.ts";
import { MobileModeMenu } from "../../📱️mobile-mode-menu/🟦️.tsx";
import { sharedDocumentRoleSwitchRefusedV1 } from "../../🧭️opening/🟦️.ts";
import { actionStageAddress, actionStageKey } from "../../../🐚️Shell/🗃️state-shapes/🟦️.ts";
import { supersedeGateV1 } from "../../../🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts";
import { buildActiveExampleAction, appOffersRegisteredExamples, examplesForLanguageV1, exampleOptionIconV1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts";
import { browserCommandHostIngressV1, commandHostIngressAvailableV1 } from "../../📨️program-invocation/required-host-ingress.ts";
import { commandAddressKey, commandCategories, commandOwnerPluginId, resolveCommands } from "../../../🛠️ShellHelpers/🎛️command-registry/🟦️.tsx";
import { resolveAppLabel, resolveManifestLabel, surfaceRoleGroupText, appModeGroupText, viewerReadOnlyNoticeText } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { isMutationKindDefinition } from "../../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { sessionWindowInstances } from "../../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import { replayRefusalNoticeTextV1 } from "../../📣️replay-refusal/🟦️.ts";
import { type ArtifactKindChoiceDraftDefinitionV1, artifactKindChoiceDraftRetirementsV1, SURFACE_ROLE_ICON_IDS } from "../../🧾️space-artifact-creation/🟦️.ts";
import { useCommandOwnerV1 } from "../🔸️command/🪪️owner/🟦️.ts";
import type { ShellCoreAfterCheckInAndSync } from "../../✅️check-in-sync/🟦️.tsx";
import { settledFaultNoticeV1 } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";

/** 🔷 Builds scope, hostMode, mobile, locks of useCommandBar. */
export function useScopeState({ core }: { readonly core: ShellCoreAfterCheckInAndSync }) {
  const {
    resolveSyncTargetSession, uiKeybindingOverrides, documentTransferRef, scope, hostMode, mobile, locks, dispatch, historyStore, exampleOptionsRef, loadedPlugins,
    session, localPrograms, uiLocale, uiTerminology, landingAppId,
    appLabelsOverlay, actionPaneStagedArgsByKey, commandStagedArgsByCommandId, activeExampleId, extraWindowInstances,
    surfaceSwitchBusy, replayShellOwnedCommandRef, openDocumentSessionsRef,
    sharedSpaceAccessRef, sharedSpaceAccessVersion,
    navigateHistory, dockLayoutStore, dockUiStateStore, panel, focusedProgram, focusedApp, focusedModeId,
    toolMeasuresByToolIdRef, startTutorialRef, toggleTutorialRecordingRef, tutorialDrivenRef, tutorialRecordingRef,
    tutorialRecorderRef, expandedCommandIdRef, commandStagedArgsByCommandIdRef,
    directBrowserActorForSession, onAction, noteShellCommand,
    onActionStable, applyModeChange, switchToSessionRole, showTransientNotice, holdTransientNotice,
    controlKeybindings, osCommands, commitUiPreference,
    selectedSpaceArtifactCreationCatalog, selectedSpaceArtifactKinds, artifactCreationChoiceRevisionRef, activateOnDemand, localDataDir
  } = core;
  const documentOpening = useSyncExternalStore(core.documents.openingStateV1.subscribe, core.documents.openingStateV1.active, core.documents.openingStateV1.active);
  const activeModeId = session?.viewState.activeModeId ?? session?.app.modes[0]?.id ?? session?.app.id ?? "";

  const focusedPluginManifest = useMemo(() => loadedPlugins.find((entry) => entry.handle.pluginId === focusedProgram?.pluginId)?.manifest, [loadedPlugins, focusedProgram?.pluginId]);
  const exampleOptions = useMemo(() => {
    const app = focusedApp;
    const examples = app ? examplesForApp(focusedPluginManifest?.examples ?? [], app) : [];
    if (!app || !appOffersRegisteredExamples(app, examples.length)) return [];
    return examplesForLanguageV1(examples, uiLocale).map((example) => ({
      id: example.id,
      label: resolveAppLabel(appLabelsOverlay, "example", example.id, resolveManifestLabel(example.label, uiTerminology, uiLocale)),
      icon: exampleOptionIconV1(example.iconId) as IconName,
    }));
  }, [focusedPluginManifest, focusedApp, appLabelsOverlay, uiTerminology, uiLocale]);
  exampleOptionsRef.current = exampleOptions;

  const exampleActivationRef = useRef<AbortController | null>(null);
  const exampleOwnerCurrent = useCommandOwnerV1(focusedProgram);
  const { documentSwitchesV1 } = core.documents;
  const { sessionRef } = core;
  useLayoutEffect(() => () => exampleActivationRef.current?.abort(), [exampleOwnerCurrent, documentSwitchesV1]);
  const dispatchActiveExample = useCallback(
    (exampleId: string) => {
      if (!session || !focusedApp || !focusedProgram || !exampleOwnerCurrent()) return;
      const plugin = loadedPlugins.find((entry) => entry.handle.pluginId === focusedProgram.pluginId)?.handle;
      if (!plugin) return;
      exampleActivationRef.current?.abort();
      const activation = exampleActivationRef.current = new AbortController();
      const switching = documentSwitchesV1.begin(exampleOptionsRef.current.find((option) => option.id === exampleId)?.label ?? resolveManifestLabel(focusedApp.label, uiTerminology, uiLocale));
      const cancelActivation = () => activation.abort(switching.signal.reason);
      const cancelSwitch = () => { switching.cancel(); switching.end(); };
      switching.signal.addEventListener("abort", cancelActivation, { once: true });
      activation.signal.addEventListener("abort", cancelSwitch, { once: true });
      const current = () => exampleOwnerCurrent() && exampleActivationRef.current === activation;
      return openExampleAfterActivation({
        examples: focusedPluginManifest?.examples ?? [], exampleId, activator: { request: activateOnDemand }, locale: uiLocale, signal: activation.signal,
        notify: (notice) => {
          if (current()) showTransientNotice(notice.text, notice.announcement.role === "alert" ? "error" : "info", `on-demand.example.${exampleId}`);
        },
        handoff: async () => {
          if (!await supersedeGateV1(sessionRef).allow(activation.signal) || activation.signal.aborted || !current()) return;
          const example = exampleOptionsRef.current.find((option) => option.id === exampleId)?.label ?? exampleId;
          const code = `example.${exampleId}`;
          const release = exampleId === "" ? undefined : holdTransientNotice(documentActivationLabel("openingExample", uiLocale, { example }), code);
          if (release !== undefined) activation.signal.addEventListener("abort", release, { once: true });
          const failed = (reason: string) => { if (!activation.signal.aborted) showTransientNotice(documentActivationLabel("exampleRefused", uiLocale, { example, reason }), "error", code); };
          let cancelOperation: (() => void) | undefined;
          try {
            const outcome = await onActionStable(buildActiveExampleAction(focusedApp.controllerId, exampleId, focusedProgram), {
              awaitCompletion: true,
              isCurrent: () => !activation.signal.aborted && current(),
              started: ({ cancel }) => {
                cancelOperation = () => { void Promise.resolve().then(cancel).catch(() => undefined); };
                if (activation.signal.aborted) cancelOperation();
                else activation.signal.addEventListener("abort", cancelOperation, { once: true });
              },
            });
            if (outcome.kind === "refused") failed(outcome.diagnostic === undefined ? inputRefusalNoticeTextV1(outcome.reason, uiLocale) : settledFaultNoticeV1(outcome.diagnostic, focusedApp, uiTerminology).text);
            return outcome;
          } catch (error) {
            failed(inputRefusalNoticeTextV1("dispatch-failed", uiLocale));
            throw error;
          } finally {
            if (cancelOperation !== undefined) activation.signal.removeEventListener("abort", cancelOperation);
            if (release !== undefined) {
              activation.signal.removeEventListener("abort", release);
              if (!activation.signal.aborted) release();
            }
          }
        },
      }).finally(() => {
        switching.signal.removeEventListener("abort", cancelActivation);
        activation.signal.removeEventListener("abort", cancelSwitch);
        switching.end();
        if (exampleActivationRef.current === activation) exampleActivationRef.current = null;
      });
    },
    [loadedPlugins, onActionStable, session, focusedApp, focusedProgram, focusedPluginManifest, activateOnDemand, uiLocale, uiTerminology, showTransientNotice, holdTransientNotice, exampleOptionsRef, exampleOwnerCurrent, documentSwitchesV1, sessionRef],
  );

  const committedExample = core.committedExamplesByProgramRef.current.get(programHistoryKeyV1(focusedProgram));
  const commitSequence = committedExample && committedExample.exampleId === activeExampleId && committedExample.inputSeq > 0 ? committedExample.inputSeq : undefined;
  /** 🎛️ Shared by the desktop navbar center cluster and the mobile panel's synthetic "App" tab (see `mobilePanelTabs`). */
  const exampleSelectElement = useMemo(() => {
    if (!session || !focusedApp || exampleOptions.length === 0 || locks.exampleId || (hostMode && focusedApp.id === landingAppId)) return null;
    return (
      <ShownDocumentPickerV1
        key="fixture"
        id="playground.navbar.fixture"
        value={activeExampleId}
        commitSequence={commitSequence}
        options={exampleOptions}
        includeNoExample={activeExampleId !== "" || !localDataDir || !offersNewDocumentV1(focusedApp)}
        onValueChange={(exampleId) => { void dispatchActiveExample(exampleId)?.catch(() => undefined); }}
      />
    );
  }, [session, focusedApp, exampleOptions, locks.exampleId, hostMode, landingAppId, activeExampleId, commitSequence, dispatchActiveExample, localDataDir]);

  /** 🧮️ Shared by the desktop navbar center cluster and the mobile panel's synthetic "App" tab (see `mobilePanelTabs`).
   * `aria-keyshortcuts` republishes the two framework mode-cycling chords on the GROUP, which is where
   * they belong: the chords step through the group rather than addressing any one button. */
  const modeSwitcherElement = useMemo(() => {
    if (!session || session.app.modes.length <= 1) return null;
    const stepShortcuts = ariaKeyshortcutsText([controlKeybindings.get(MODE_STEP_CONTROL_IDS.next), controlKeybindings.get(MODE_STEP_CONTROL_IDS.previous)].filter(Boolean).join(","));
    return (
      <ButtonGroup key="modes" id="playground.navbar.modes" role="group" aria-label={appModeGroupText(uiLocale)} aria-keyshortcuts={stepShortcuts}>
        {session.app.modes.map((mode) => {
          const isActive = activeModeId === mode.id;
          return (
            <ButtonGroupItem
              key={mode.id}
              id={`playground.navbar.modes.${mode.id}`}
              className={cn(isActive && interactiveActiveFillClass)}
              data-state={isActive ? "on" : undefined}
              aria-pressed={isActive}
              onClick={() => applyModeChange(mode.id)}
              icon={mode.iconId}
              text={resolveAppLabel(appLabelsOverlay, "mode", mode.id, resolveManifestLabel(mode.label as LocalizedLabel | string, uiTerminology, uiLocale))}
            />
          );
        })}
      </ButtonGroup>
    );
  }, [session, activeModeId, applyModeChange, appLabelsOverlay, controlKeybindings, uiTerminology, uiLocale]);

  /** 📱️ {@link modeSwitcherElement} as one menu, for the phone navbar. */
  const mobileModeMenuElement = useMemo(() => {
    if (!session || session.app.modes.length <= 1) return null;
    const modes = session.app.modes.map((mode) => ({ id: mode.id, iconId: mode.iconId, text: resolveAppLabel(appLabelsOverlay, "mode", mode.id, resolveManifestLabel(mode.label as LocalizedLabel | string, uiTerminology, uiLocale)) }));
    const stepShortcuts = ariaKeyshortcutsText([controlKeybindings.get(MODE_STEP_CONTROL_IDS.next), controlKeybindings.get(MODE_STEP_CONTROL_IDS.previous)].filter(Boolean).join(","));
    return <MobileModeMenu key="modes" label={appModeGroupText(uiLocale)} modes={modes} activeModeId={activeModeId} keyshortcuts={stepShortcuts} onModeChange={applyModeChange} />;
  }, [session, activeModeId, applyModeChange, appLabelsOverlay, controlKeybindings, uiTerminology, uiLocale]);

  /** 👁️✏️ The plugin's editor/viewer pair for the OPEN document's dialect, or `null` when it declares
   * fewer than two surfaces for it — which is exactly when the role group must not render. */
  const sessionRoleApps = useMemo((): Readonly<Record<AppRole, AppDefinition>> | null => {
    if (focusedProgram === null || focusedApp === null) return null;
    const apps = loadedPlugins.find((entry) => entry.handle.pluginId === focusedProgram.pluginId)?.manifest.apps ?? [];
    return surfaceRoleAppsV1(apps, focusedApp.dialect);
  }, [loadedPlugins, focusedProgram, focusedApp]);
  const roleDocument = focusedProgram === null ? undefined : [...openDocumentSessionsRef.current.values()].find((entry) =>
    entry.session.pluginId === focusedProgram.pluginId && entry.session.instanceId === focusedProgram.instanceId && entry.session.app.id === focusedProgram.appId);

  /** 🔸️ Navbar role group — the in-shell control that makes `…#viewer` reachable without a
   * reload (`📓️audit-window-inventory-2026-09-12.md` §4 P0 item 2). Labels come from each target
   * `AppDefinition`'s OWN localized label, so en/de follow the plugin rather than a shell dictionary.
   * Uses a compact icon pair in the mobile navbar, with the same labels and switch actions. */
  const roleSwitcherElement = useMemo(() => {
    if (focusedProgram === null || focusedApp === null || sessionRoleApps === null || (focusedProgram.spawnedId !== null && roleDocument === undefined)) return null;
    const scope = roleDocument?.scope;
    const access = scope === undefined ? null : (sharedSpaceAccessRef.current.get(scope.spaceId) ?? null);
    const refused = (role: AppRole, isActive: boolean): boolean => !isActive && sharedDocumentRoleSwitchRefusedV1(access, role);
    return (
      <ButtonGroup key="roles" id="playground.navbar.roles" role="group" className="shrink-0" aria-label={surfaceRoleGroupText(uiLocale)} aria-busy={surfaceSwitchBusy || undefined}>
        {SURFACE_ROLE_ORDER.map((role) => {
          const app = sessionRoleApps[role];
          const isActive = focusedApp.role === role;
          const label = resolveManifestLabel(app.label as LocalizedLabel | string, uiTerminology, uiLocale);
          const readOnlyNotice = isActive && role === "viewer" ? viewerReadOnlyNoticeText(uiLocale) : undefined;
          const roleRefused = refused(role, isActive);
          const title = readOnlyNotice ?? (mobile ? label : undefined);
          return (
            <ButtonGroupItem
              key={role}
              id={SURFACE_ROLE_CONTROL_IDS[role]}
              className={cn(isActive && interactiveActiveFillClass, mobile && "px-0 [&_[data-slot=inline-label]]:hidden")}
              style={mobile ? { minInlineSize: "2.75rem" } : undefined}
              data-state={isActive ? "on" : undefined}
              data-role={role}
              data-app-id={isActive ? focusedApp.id : undefined}
              {...(mobile ? { "aria-label": label } : {})}
              aria-pressed={isActive}
              disabled={roleButtonDisabledV1(isActive, surfaceSwitchBusy, roleRefused)}
              aria-description={roleRefused ? replayRefusalNoticeTextV1("view-only-access", uiLocale) : readOnlyNotice}
              aria-keyshortcuts={ariaKeyshortcutsText(controlKeybindings.get(SURFACE_ROLE_CONTROL_IDS[role]))}
              {...(title ? { title } : {})}
              onClick={() => void switchToSessionRole(role).catch((switchError) => console.error(`role switch to ${role} failed`, switchError))}
              icon={SURFACE_ROLE_ICON_IDS[role]}
              text={mobile ? undefined : label}
            />
          );
        })}
      </ButtonGroup>
    );
  }, [focusedProgram, focusedApp, roleDocument, sessionRoleApps, surfaceSwitchBusy, switchToSessionRole, controlKeybindings, uiTerminology, uiLocale, sharedSpaceAccessVersion, mobile]);

  const commandDefinitions = useMemo(() =>
    resolveCommands(osCommands, focusedPluginManifest, focusedApp, focusedModeId, appLabelsOverlay, uiTerminology, uiLocale, localPrograms.map((entry) => entry.manifest), selectedSpaceArtifactKinds),
    [osCommands, focusedPluginManifest, focusedApp, focusedModeId, appLabelsOverlay, uiTerminology, uiLocale, localPrograms, selectedSpaceArtifactKinds]);
  const needsHostIngress = useMemo(() =>
    commandDefinitions.some(entry => !commandHostIngressAvailableV1(entry.definition, null)), [commandDefinitions]);
  const commandTarget = needsHostIngress ? resolveSyncTargetSession() : null;
  const ingress = browserCommandHostIngressV1(() => commandTarget === null ? null : directBrowserActorForSession(commandTarget));
  const commandPluginId = commandTarget?.pluginId;
  const resolvedCommands = useMemo(() => commandDefinitions.filter(entry =>
    (focusedApp?.role !== "viewer" || !isMutationKindDefinition(entry.definition)) &&
    commandHostIngressAvailableV1(entry.definition,
      entry.address.owner !== "os" && commandOwnerPluginId(entry.address.owner) === commandPluginId ? ingress : null)),
    [commandDefinitions, focusedApp?.role, commandPluginId, ingress]);

  useLayoutEffect(() => {
    const revision = selectedSpaceArtifactCreationCatalog?.choiceRevision;
    if (artifactCreationChoiceRevisionRef.current === revision) return;
    artifactCreationChoiceRevisionRef.current = revision;
    const choiceArgs = (args: readonly { readonly id: string; readonly schema: { readonly kind: string; readonly format?: { readonly kind: string } } }[]) =>
      args.map((arg) => ({ id: arg.id, artifactKind: arg.schema.kind === "string" && arg.schema.format?.kind === "artifactKind" }));
    const actionDefinitions: ArtifactKindChoiceDraftDefinitionV1[] = [];
    if (session !== null) {
      for (const instance of sessionWindowInstances(session.app, extraWindowInstances)) {
        const kind = session.app.windowKinds.find((candidate) => candidate.id === instance.windowKindId);
        if (kind === undefined) continue;
        for (const definition of resolveWindowActions(session.app, kind)) actionDefinitions.push({ ownerId: actionStageKey(instance.id, definition.id), args: choiceArgs(definition.args) });
      }
    }
    for (const spawned of panel?.spawnedApps ?? []) {
      const app = loadedPlugins.find((entry) => entry.handle.pluginId === spawned.pluginId)?.manifest.apps.find((candidate) => candidate.id === spawned.appId);
      if (app === undefined) continue;
      for (const guest of core.spawnedWorkspacesRef.current.read(spawned)?.windows ?? []) {
        const instance = { ...guest, id: spawnedWindowInstanceIdV1(spawned.id, guest.id) };
        const kind = app.windowKinds.find((candidate) => candidate.id === instance.windowKindId);
        if (kind === undefined) continue;
        for (const definition of resolveWindowActions(app, kind)) actionDefinitions.push({ ownerId: actionStageKey(instance.id, definition.id), args: choiceArgs(definition.args) });
      }
    }
    for (const retirement of artifactKindChoiceDraftRetirementsV1(actionPaneStagedArgsByKey, actionDefinitions)) {
      const [windowId, actionId] = actionStageAddress(retirement.ownerId);
      dispatch({ type: "STAGE_ACTION_ARG", windowId, actionId, argId: retirement.argId, value: undefined });
    }
    const commandDefinitions = resolvedCommands.map((entry) => ({ ownerId: commandAddressKey(entry.address), args: choiceArgs(entry.definition.args) }));
    for (const retirement of artifactKindChoiceDraftRetirementsV1(commandStagedArgsByCommandId, commandDefinitions)) {
      dispatch({ type: "STAGE_COMMAND_ARG", commandId: retirement.ownerId, argId: retirement.argId, value: undefined });
    }
  }, [actionPaneStagedArgsByKey, commandStagedArgsByCommandId, extraWindowInstances, loadedPlugins, panel?.spawnedApps, resolvedCommands, selectedSpaceArtifactCreationCatalog?.choiceRevision, session]);

  const commandCategoryList = useMemo(() => commandCategories(resolvedCommands), [resolvedCommands, uiLocale]);
  return { hostPorts: core.hostPorts, documentOpening, resolveSyncTargetSession, uiKeybindingOverrides, documentTransferRef, resolvedCommands, expandedCommandIdRef, dispatch, commandStagedArgsByCommandIdRef, startTutorialRef, toggleTutorialRecordingRef, scope, navigateHistory, commitUiPreference, dockLayoutStore, dockUiStateStore, locks, noteShellCommand, uiTerminology, session, tutorialRecordingRef, tutorialDrivenRef, tutorialRecorderRef, showTransientNotice, uiLocale, directBrowserActorForSession, historyStore, replayShellOwnedCommandRef, mobile, commandCategoryList, focusedApp, focusedProgram, focusedModeId, toolMeasuresByToolIdRef, onActionStable, focusedPluginManifest, exampleOptions, dispatchActiveExample, exampleSelectElement, modeSwitcherElement, mobileModeMenuElement, roleSwitcherElement };
}
