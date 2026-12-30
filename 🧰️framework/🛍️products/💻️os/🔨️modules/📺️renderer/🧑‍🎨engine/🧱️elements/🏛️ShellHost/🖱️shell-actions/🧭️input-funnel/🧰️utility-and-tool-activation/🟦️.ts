/** 🧰️ The shell-intercepted utility and tool activation of the input funnel.
 *
 * 🧱️ Child module of {@link ../../🟦️.ts | useShellActions}: each function is one stage of the shell input funnel (`onAction`), moved verbatim. */
import { type ActionDescriptor, resolveUiDirtyScope, windowViewContext } from "@semio-tech/framework";
import { type MountedProgramV1, programOfWindowV1, programUtilitiesV1 } from "../🎯️program-of-window/🟦️.ts";
import { causalOrderKeyV1, expectedGenerationFromArgsV1, resolveUtilityActivationV1, type InputCommitReceiptV1, type InputDiagnosticV1, type InputDraftDispositionV1, type InputOutcomeV1, type InputRefusalReasonV1, type ShellInputActionV1 } from "../../../🎯️input-ledger/🟦️.ts";
import type { ViewModel } from "../../../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import { leftoverWorldSelectionOverlayV1, publishLeftoverWorldSelectionV1 } from "../../../../🌐️World3dHost/🔗️instance-selection/🟦️.ts";
import { resolveUtilities } from "../../../../🛠️ShellHelpers/🌳️tree-windows/🟦️.tsx";
import { encodeWindowActionInvocation } from "../../../📨️window-invocation/🟦️.ts";
import { announceV1 } from "../../../../📢️announce/🟦️.ts";
import { noteAuthorUtilityV1, UTILITY_CHOICE_MARK_V1 } from "../../../🎯️requested-utility/🙋️author-choice/🟦️.ts";
import { noteAppToolChoiceV1 } from "../../../🧰️tool-choice/🟦️.ts";
import { noticeWordsV1 } from "../../../../🛠️ShellHelpers/🔤️notice-words/🟦️.ts";
import type { ShellCoreAfterShellUriAndDocuments } from "../../../🗄️shell-uri-documents/🟦️.ts";

/** 🔧️ Compare-and-sets a window's utility register and forwards the resolved utility to the owning program. */
export async function handleSetActiveUtilityAction({ activeWindowIdRef, activeUtilityByWindowIdRef, writeUtilityRegister, toolCell, completeIntroductionInteraction, loadedPlugins, uiLocaleRef, uiTerminologyRef, applyHistoryPatch, applyLeftoverInteractionView, isCurrentEffectOwner, applyHostEffects, action, refuse, ownerProgram, windowIsCurrent, entry, primaryActionOwner, applied }: Pick<ShellCoreAfterShellUriAndDocuments, "activeWindowIdRef" | "activeUtilityByWindowIdRef" | "writeUtilityRegister" | "completeIntroductionInteraction" | "loadedPlugins" | "uiLocaleRef" | "uiTerminologyRef" | "applyHistoryPatch" | "applyLeftoverInteractionView" | "isCurrentEffectOwner" | "applyHostEffects"> & {
  readonly toolCell: ShellCoreAfterShellUriAndDocuments["toolRegisterRef"]["current"];
  readonly action: ShellInputActionV1;
  readonly refuse: (reason: InputRefusalReasonV1, detail?: string, alreadyNotified?: boolean, diagnostic?: InputDiagnosticV1, draftDisposition?: InputDraftDispositionV1) => InputOutcomeV1;
  readonly ownerProgram: MountedProgramV1;
  readonly windowIsCurrent: () => boolean;
  readonly entry: ReturnType<ShellCoreAfterShellUriAndDocuments["inputLedgerRef"]["current"]["issue"]>;
  readonly primaryActionOwner: ReturnType<ShellCoreAfterShellUriAndDocuments["captureEffectOwner"]>;
  readonly applied: (commit?: InputCommitReceiptV1) => InputOutcomeV1;
}) {
  const args = typeof action.args === "object" && action.args != null ? (action.args as { utilityId?: unknown; select?: unknown }) : {};
  const windowId = entry.provenance.windowId;
  if (!windowId) return refuse("view-state-unresolved", "no target window");
  const target = programOfWindowV1(windowId, ownerProgram);
  if (!target) return refuse("view-state-unresolved", `window=${windowId}`);
  const { session: utilitySession, extraInstances: utilityExtraInstances, guestWindowId: utilityGuestWindowId, windows: windowInstances } = target;
  const instance = windowInstances.find(candidate => candidate.id === utilityGuestWindowId);
  const kind = utilitySession.app.windowKinds.find(candidate => candidate.id === instance?.windowKindId);
  if (!instance || !kind) return refuse("view-state-unresolved", `window=${windowId}`);
  const requestedUtility = args.utilityId;
  if (typeof requestedUtility !== "string" || (requestedUtility && !resolveUtilities(utilitySession.app, kind).some(utility => utility.id === requestedUtility))) {
    return refuse("undeclared-action", `window=${windowId} utility=${String(requestedUtility)}`);
  }
  const program = loadedPlugins.find(entry => entry.handle.pluginId === utilitySession.pluginId)?.handle;
  if (program?.commitSettled) {
    try {
      await program.commitSettled(utilitySession.instanceId);
    } catch (error) {
      return refuse("dispatch-failed", String(error));
    }
  }
  if (!windowIsCurrent() || !isCurrentEffectOwner(primaryActionOwner)) return refuse("owner-mismatch", "utility owner was replaced");
  const prior = activeUtilityByWindowIdRef.current[windowId] ?? null;
  const next = resolveUtilityActivationV1(prior, requestedUtility, args.select === true);
  const viewInputsChanged = prior !== next;
  const expected = expectedGenerationFromArgsV1(action.args);
  const write = writeUtilityRegister(windowId, next, expected);
  if (write.kind === "refused") return refuse("stale-generation", `window=${windowId} expected=${write.expected} current=${write.register.generation}`);
  if (entry.provenance.origin === "user" || entry.provenance.origin === "gesture") noteAuthorUtilityV1(activeWindowIdRef, windowId, entry.provenance.inputSeq, (action.args as { [UTILITY_CHOICE_MARK_V1]?: number } | null)?.[UTILITY_CHOICE_MARK_V1]);
  if (next) completeIntroductionInteraction((interaction) => interaction.on.kind === "utility" && interaction.on.id === next);
  const spoken = viewInputsChanged && next ? (utilitySession.app.utilities ?? []).find((utility) => utility.id === next) : undefined;
  if (spoken) announceV1(noticeWordsV1(spoken.label, uiLocaleRef.current, uiTerminologyRef.current));
  if (program) {
    const refreshedBody = viewInputsChanged ? instance.bodyKey : undefined;
    const viewState = windowViewContext(
      {
        ...utilitySession.viewState,
        locale: uiLocaleRef.current,
        terminology: uiTerminologyRef.current,
        activeToolId: toolCell.read().value ?? undefined,
        activeUtilityByWindowId: programUtilitiesV1(target, activeUtilityByWindowIdRef.current),
        windowInstances: windowInstances.map((instance) => ({ id: instance.id, windowKindId: instance.windowKindId })),
      },
      utilityGuestWindowId,
    );
    if (!viewState) return refuse("view-state-unresolved", `window=${windowId}`);
    const forwarded: ActionDescriptor = { controllerId: action.controllerId, action: action.action, args: { utilityId: next } };
    try {
      const response = await program.handleAction(utilitySession.instanceId, encodeWindowActionInvocation({ ...utilitySession, viewState }, forwarded, utilityExtraInstances, utilityGuestWindowId), viewState, { order: causalOrderKeyV1(entry.provenance) });
      applyHistoryPatch(response.historyPatch, false, { pluginId: utilitySession.pluginId, instanceId: utilitySession.instanceId });
      if (windowIsCurrent() && isCurrentEffectOwner(primaryActionOwner)) {
        applyLeftoverInteractionView(response.output, windowId, utilitySession);
        await applyHostEffects(response.requestedEffects ?? [], { ...utilitySession, viewState }, resolveUiDirtyScope(response.uiScope), primaryActionOwner, refreshedBody);
      }
    } catch (error) {
      return refuse("dispatch-failed", String(error));
    }
  }
  return applied();
}

/** 🛠️ Compare-and-sets the app tool register and forwards the tool to the program. */
export async function handleSetActiveToolAction({ overlayRoot, toolCell, focused, writeToolRegister, completeIntroductionInteraction, loadedPlugins, uiLocaleRef, uiTerminologyRef, activeUtilityByWindowIdRef, applyHistoryPatch, applyLeftoverInteractionView, isCurrentEffectOwner, applyHostEffects, action, refuse, target, entry, primaryActionOwner, applied }: Pick<ShellCoreAfterShellUriAndDocuments, "writeToolRegister" | "completeIntroductionInteraction" | "loadedPlugins" | "uiLocaleRef" | "uiTerminologyRef" | "activeUtilityByWindowIdRef" | "applyHistoryPatch" | "applyLeftoverInteractionView" | "isCurrentEffectOwner" | "applyHostEffects"> & {
  readonly action: ShellInputActionV1;
  readonly refuse: (reason: InputRefusalReasonV1, detail?: string, alreadyNotified?: boolean, diagnostic?: InputDiagnosticV1, draftDisposition?: InputDraftDispositionV1) => InputOutcomeV1;
  readonly toolCell: ShellCoreAfterShellUriAndDocuments["toolRegisterRef"]["current"];
  readonly overlayRoot: object | undefined;
  readonly focused: boolean;
  readonly target: MountedProgramV1 & { readonly guestWindowId?: string };
  readonly entry: ReturnType<ShellCoreAfterShellUriAndDocuments["inputLedgerRef"]["current"]["issue"]>;
  readonly primaryActionOwner: ReturnType<ShellCoreAfterShellUriAndDocuments["captureEffectOwner"]>;
  readonly applied: (commit?: InputCommitReceiptV1) => InputOutcomeV1;
}) {
  const args = typeof action.args === "object" && action.args != null ? (action.args as { toolId?: unknown }) : {};
  const requestedTool = args.toolId;
  if (typeof requestedTool !== "string" || (requestedTool && !target.session.app.tools?.some(tool => tool.id === requestedTool))) {
    return refuse("undeclared-action", `app=${target.session.app.id} tool=${String(requestedTool)}`);
  }
  const next = resolveUtilityActivationV1(toolCell.read().value, requestedTool);
  const expected = expectedGenerationFromArgsV1(action.args);
  const write = writeToolRegister(next, expected, toolCell);
  if (write.kind === "refused") return refuse("stale-generation", `tool expected=${write.expected} current=${write.register.generation}`);
  if (entry.provenance.origin === "user" || entry.provenance.origin === "gesture") noteAppToolChoiceV1(toolCell, entry.provenance.inputSeq);
  const priorToolLeftover = leftoverWorldSelectionOverlayV1(overlayRoot, target.spawnedId);
  publishLeftoverWorldSelectionV1(
    {
      ids: priorToolLeftover?.ids ?? [],
      hoveredId: priorToolLeftover?.hoveredId ?? null,
      hoveredDomain: priorToolLeftover?.hoveredDomain,
      gumballActive: priorToolLeftover?.gumballActive ?? false,
      gumballAnchorId: priorToolLeftover?.gumballAnchorId ?? null,
      activeToolId: next,
    },
    { kind: "document", program: target.spawnedId },
    overlayRoot,
  );
  if (focused && next) completeIntroductionInteraction((interaction) => interaction.on.kind === "tool" && interaction.on.id === next);
  const { session: toolSession, extraInstances: toolExtraInstances, guestWindowId: toolGuestWindowId, windows: toolWindows } = target;
  if (!toolGuestWindowId) return applied();
  const pluginEntry = loadedPlugins.find((entry) => entry.handle.pluginId === toolSession.pluginId);
  const program = pluginEntry?.handle;
  if (program) {
    const baseToolViewState: ViewModel = {
      ...toolSession.viewState,
      locale: uiLocaleRef.current,
      terminology: uiTerminologyRef.current,
      activeToolId: next ?? undefined,
      windowInstances: toolWindows.map((instance) => ({ id: instance.id, windowKindId: instance.windowKindId })),
      activeUtilityByWindowId: programUtilitiesV1(target, activeUtilityByWindowIdRef.current),
    };
    const viewState = windowViewContext(baseToolViewState, toolGuestWindowId);
    if (!viewState) return refuse("view-state-unresolved", `tool window=${toolGuestWindowId}`);
    const forwarded: ActionDescriptor = { controllerId: toolSession.app.controllerId, action: action.action, args: { toolId: next } };
    try {
      const response = await program.handleAction(toolSession.instanceId, encodeWindowActionInvocation({ ...toolSession, viewState }, forwarded, toolExtraInstances, toolGuestWindowId), viewState, { order: causalOrderKeyV1(entry.provenance) });
      applyHistoryPatch(response.historyPatch, false, { pluginId: toolSession.pluginId, instanceId: toolSession.instanceId });
      if (isCurrentEffectOwner(primaryActionOwner)) applyLeftoverInteractionView(response.output, target.hostId(toolGuestWindowId), toolSession);
      if (isCurrentEffectOwner(primaryActionOwner)) await applyHostEffects(response.requestedEffects ?? [], { ...toolSession, viewState }, { kind: "full" }, primaryActionOwner);
    } catch (error) {
      return refuse("dispatch-failed", String(error));
    }
  }
  return applied();
}
