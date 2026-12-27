/** 🧰️ The shell-intercepted utility and tool activation of the input funnel.
 *
 * 🧱️ Child module of {@link ../../🟦️.ts | useShellActions}: each function is one stage of the shell input funnel (`onAction`), moved verbatim. */
import { KEY_SELECTS_V1, toolChoiceV1 } from "../../../🧰️tool-choice/🟦️.ts";
import { type ActionDescriptor, resolveUiDirtyScope, panelViewContext, windowViewContext } from "@semio-tech/framework";
import { guestActiveUtilityByWindowIdV1 } from "../../../🪟️spawned-program/🟦️.ts";
import { causalOrderKeyV1, expectedGenerationFromArgsV1, resolveUtilityActivationV1, type InputCommitReceiptV1, type InputDiagnosticV1, type InputDraftDispositionV1, type InputOutcomeV1, type InputRefusalReasonV1, type ShellInputActionV1 } from "../../../🎯️input-ledger/🟦️.ts";
import { type ActiveSession } from "../../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import type { ViewModel } from "../../../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import { leftoverWorldSelectionOverlayV1, publishLeftoverWorldSelectionV1 } from "../../../../🌐️World3dHost/🔗️instance-selection/🟦️.ts";
import { sessionWindowInstances } from "../../../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import { encodeWindowActionInvocation } from "../../../📨️window-invocation/🟦️.ts";
import { announceV1 } from "../../../../📢️announce/🟦️.ts";
import { noteAuthorUtilityV1 } from "../../../🎯️requested-utility/🙋️author-choice/🟦️.ts";
import { noticeWordsV1 } from "../../../../🛠️ShellHelpers/🔤️notice-words/🟦️.ts";
import type { ShellCoreAfterShellUriAndDocuments } from "../../../🗄️shell-uri-documents/🟦️.ts";

/** 🔧️ Compare-and-sets a window's utility register and forwards the resolved utility to the owning program. */
export async function handleSetActiveUtilityAction({ activeWindowIdRef, activeUtilityByWindowIdRef, writeUtilityRegister, activeToolIdRef, completeIntroductionInteraction, loadedPlugins, uiLocaleRef, uiTerminologyRef, spawnedIdsRef, applyHistoryPatch, applyLeftoverInteractionView, isCurrentEffectOwner, applyHostEffects, action, refuse, programOfWindow, entry, primaryActionOwner, applied }: Pick<ShellCoreAfterShellUriAndDocuments, "activeWindowIdRef" | "activeUtilityByWindowIdRef" | "writeUtilityRegister" | "activeToolIdRef" | "completeIntroductionInteraction" | "loadedPlugins" | "uiLocaleRef" | "uiTerminologyRef" | "spawnedIdsRef" | "applyHistoryPatch" | "applyLeftoverInteractionView" | "isCurrentEffectOwner" | "applyHostEffects"> & {
  readonly action: ShellInputActionV1;
  readonly refuse: (reason: InputRefusalReasonV1, detail?: string, alreadyNotified?: boolean, diagnostic?: InputDiagnosticV1, draftDisposition?: InputDraftDispositionV1) => InputOutcomeV1;
  readonly programOfWindow: (windowId: string) => { readonly spawnedId: string | null; readonly session: ActiveSession; readonly extraInstances: readonly { readonly id: string; readonly windowKindId: string; }[]; readonly guestWindowId: string; readonly spawnedWindows: readonly { readonly id: string; readonly windowKindId: string; readonly bodyKey: string }[] | null; } | undefined;
  readonly entry: ReturnType<ShellCoreAfterShellUriAndDocuments["inputLedgerRef"]["current"]["issue"]>;
  readonly primaryActionOwner: ReturnType<ShellCoreAfterShellUriAndDocuments["captureEffectOwner"]>;
  readonly applied: (commit?: InputCommitReceiptV1) => InputOutcomeV1;
}) {
  const args = typeof action.args === "object" && action.args != null ? (action.args as { utilityId?: unknown; windowId?: unknown }) : {};
  const windowId = typeof args.windowId === "string" && args.windowId ? args.windowId : (activeWindowIdRef.current ?? "");
  if (!windowId) return refuse("view-state-unresolved", "no target window");
  const target = programOfWindow(windowId);
  if (!target) return refuse("view-state-unresolved", `window=${windowId}`);
  const requestedUtility = typeof args.utilityId === "string" ? args.utilityId : "";
  const prior = activeUtilityByWindowIdRef.current[windowId] ?? null;
  const next = (action.args as Readonly<{ [KEY_SELECTS_V1]?: boolean }> | null | undefined)?.[KEY_SELECTS_V1] ? requestedUtility : resolveUtilityActivationV1(prior, requestedUtility);
  const viewInputsChanged = prior !== next;
  const expected = expectedGenerationFromArgsV1(action.args);
  const write = writeUtilityRegister(windowId, next, expected);
  if (write.kind === "refused") return refuse("stale-generation", `window=${windowId} expected=${write.expected} current=${write.register.generation}`);
  if (next && (entry.provenance.origin === "user" || entry.provenance.origin === "gesture")) toolChoiceV1.chose(windowId, next);
  if (entry.provenance.origin === "user" || entry.provenance.origin === "gesture") noteAuthorUtilityV1(activeWindowIdRef, windowId, entry.provenance.inputSeq);
  if (next) completeIntroductionInteraction((interaction) => interaction.on.kind === "utility" && interaction.on.id === next);
  const { spawnedId: utilitySpawnedId, session: utilitySession, extraInstances: utilityExtraInstances, guestWindowId: utilityGuestWindowId, spawnedWindows: utilityWindows } = target;
  const spoken = viewInputsChanged && next ? (utilitySession.app.utilities ?? []).find((utility) => utility.id === next) : undefined;
  if (spoken) announceV1(noticeWordsV1(spoken.label, uiLocaleRef.current, uiTerminologyRef.current));
  const pluginEntry = loadedPlugins.find((entry) => entry.handle.pluginId === utilitySession.pluginId);
  const program = pluginEntry?.handle;
  if (program) {
    const windowInstances = utilityWindows ?? sessionWindowInstances(utilitySession.app, utilityExtraInstances);
    const refreshedBody = viewInputsChanged ? windowInstances.find((instance) => instance.id === utilityGuestWindowId)?.bodyKey : undefined;
    const viewState = windowViewContext(
      {
        ...utilitySession.viewState,
        locale: uiLocaleRef.current,
        terminology: uiTerminologyRef.current,
        activeToolId: activeToolIdRef.current ?? undefined,
        activeUtilityByWindowId: guestActiveUtilityByWindowIdV1(activeUtilityByWindowIdRef.current, utilitySpawnedId, spawnedIdsRef.current),
        windowInstances: windowInstances.map((instance) => ({ id: instance.id, windowKindId: instance.windowKindId })),
      },
      utilityGuestWindowId,
    );
    if (!viewState) return refuse("view-state-unresolved", `window=${windowId}`);
    const forwarded: ActionDescriptor = { controllerId: action.controllerId, action: action.action, args: { utilityId: next } };
    try {
      await program.commitSettled?.(utilitySession.instanceId);
      const response = await program.handleAction(utilitySession.instanceId, encodeWindowActionInvocation({ ...utilitySession, viewState }, forwarded, utilityExtraInstances, utilityGuestWindowId), viewState, { order: causalOrderKeyV1(entry.provenance) });
      applyHistoryPatch(response.historyPatch, false, { pluginId: utilitySession.pluginId, instanceId: utilitySession.instanceId });
      applyLeftoverInteractionView(response.output, windowId);
      if (isCurrentEffectOwner(primaryActionOwner)) {
        await applyHostEffects(response.requestedEffects ?? [], { ...utilitySession, viewState }, resolveUiDirtyScope(response.uiScope), primaryActionOwner, refreshedBody);
      }
    } catch (error) {
      return refuse("dispatch-failed", String(error));
    }
  }
  return applied();
}

/** 🛠️ Compare-and-sets the app tool register and forwards the tool to the program. */
export async function handleSetActiveToolAction({ activeToolIdRef, writeToolRegister, completeIntroductionInteraction, activeWindowIdRef, loadedPlugins, uiLocaleRef, uiTerminologyRef, activeUtilityByWindowIdRef, spawnedIdsRef, applyHistoryPatch, applyLeftoverInteractionView, isCurrentEffectOwner, applyHostEffects, action, refuse, programOfWindow, entry, primaryActionOwner, applied }: Pick<ShellCoreAfterShellUriAndDocuments, "activeToolIdRef" | "writeToolRegister" | "completeIntroductionInteraction" | "activeWindowIdRef" | "loadedPlugins" | "uiLocaleRef" | "uiTerminologyRef" | "activeUtilityByWindowIdRef" | "spawnedIdsRef" | "applyHistoryPatch" | "applyLeftoverInteractionView" | "isCurrentEffectOwner" | "applyHostEffects"> & {
  readonly action: ShellInputActionV1;
  readonly refuse: (reason: InputRefusalReasonV1, detail?: string, alreadyNotified?: boolean, diagnostic?: InputDiagnosticV1, draftDisposition?: InputDraftDispositionV1) => InputOutcomeV1;
  readonly programOfWindow: (windowId: string) => { readonly spawnedId: string | null; readonly session: ActiveSession; readonly extraInstances: readonly { readonly id: string; readonly windowKindId: string; }[]; readonly guestWindowId: string; readonly spawnedWindows: readonly { readonly id: string; readonly windowKindId: string; readonly bodyKey: string }[] | null; } | undefined;
  readonly entry: ReturnType<ShellCoreAfterShellUriAndDocuments["inputLedgerRef"]["current"]["issue"]>;
  readonly primaryActionOwner: ReturnType<ShellCoreAfterShellUriAndDocuments["captureEffectOwner"]>;
  readonly applied: (commit?: InputCommitReceiptV1) => InputOutcomeV1;
}) {
  const args = typeof action.args === "object" && action.args != null ? (action.args as { toolId?: unknown }) : {};
  const target = programOfWindow(activeWindowIdRef.current ?? "");
  if (!target) return refuse("view-state-unresolved", "tool window owner unavailable");
  const requestedTool = typeof args.toolId === "string" ? args.toolId : "";
  const next = resolveUtilityActivationV1(activeToolIdRef.current, requestedTool);
  const expected = expectedGenerationFromArgsV1(action.args);
  const write = writeToolRegister(next, expected);
  if (write.kind === "refused") return refuse("stale-generation", `tool expected=${write.expected} current=${write.register.generation}`);
  const priorToolLeftover = leftoverWorldSelectionOverlayV1();
  publishLeftoverWorldSelectionV1(
    {
      ids: priorToolLeftover?.ids ?? [],
      hoveredId: priorToolLeftover?.hoveredId ?? null,
      hoveredDomain: priorToolLeftover?.hoveredDomain,
      gumballActive: priorToolLeftover?.gumballActive ?? false,
      gumballAnchorId: priorToolLeftover?.gumballAnchorId ?? null,
      activeToolId: next,
    },
    { kind: "document" },
  );
  if (next) completeIntroductionInteraction((interaction) => interaction.on.kind === "tool" && interaction.on.id === next);
  const { spawnedId: toolSpawnedId, session: toolSession, extraInstances: toolExtraInstances, guestWindowId: toolGuestWindowId, spawnedWindows: toolWindows } = target;
  const pluginEntry = loadedPlugins.find((entry) => entry.handle.pluginId === toolSession.pluginId);
  const program = pluginEntry?.handle;
  if (program) {
    const baseToolViewState: ViewModel = {
      ...toolSession.viewState,
      locale: uiLocaleRef.current,
      terminology: uiTerminologyRef.current,
      activeToolId: next ?? undefined,
      windowInstances: (toolWindows ?? sessionWindowInstances(toolSession.app, toolExtraInstances)).map((instance) => ({ id: instance.id, windowKindId: instance.windowKindId })),
      activeUtilityByWindowId: guestActiveUtilityByWindowIdV1(activeUtilityByWindowIdRef.current, toolSpawnedId, spawnedIdsRef.current),
    };
    const viewState = toolGuestWindowId ? windowViewContext(baseToolViewState, toolGuestWindowId) : panelViewContext(baseToolViewState);
    if (!viewState) return refuse("view-state-unresolved", `tool window=${toolGuestWindowId}`);
    const forwarded: ActionDescriptor = { controllerId: toolSession.app.controllerId, action: action.action, args: { toolId: next } };
    await program
      .handleAction(toolSession.instanceId, encodeWindowActionInvocation({ ...toolSession, viewState }, forwarded, toolExtraInstances, toolGuestWindowId || undefined), viewState, { order: causalOrderKeyV1(entry.provenance) })
      .then((response) => {
        applyHistoryPatch(response.historyPatch, false, { pluginId: toolSession.pluginId, instanceId: toolSession.instanceId });
        applyLeftoverInteractionView(response.output);
        if (!isCurrentEffectOwner(primaryActionOwner)) return;
        return applyHostEffects(response.requestedEffects ?? [], { ...toolSession, viewState }, { kind: "full" }, primaryActionOwner);
      })
      .catch((toolError) => undefined);
  }
  return applied();
}
