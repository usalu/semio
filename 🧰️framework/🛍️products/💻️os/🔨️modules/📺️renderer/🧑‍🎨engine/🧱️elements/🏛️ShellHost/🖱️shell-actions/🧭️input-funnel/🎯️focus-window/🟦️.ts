/** 🎯️ The shell-intercepted `focusWindow` action of the input funnel: opens the window kind when it is closed, raises it, moves the keyboard focus into it and announces it politely (the transient notice is a live `status` region) in the interface language.
 *
 * 🧱️ Child module of {@link ../../🟦️.ts | useShellActions}; the planning is the pure {@link ../../../🎯️focus-window/🟦️.ts | focus-window} module the language-agnostic fixture drives. */
import { type LocalizedLabel, type ShellLocale, windowLayoutWindowIdsV1 } from "@semio-tech/framework";
import { type WindowLayoutNode, dropWindow } from "@semio-tech/ui-layout";
import { type InputCommitReceiptV1, type InputDiagnosticV1, type InputDraftDispositionV1, type InputOutcomeV1, type InputRefusalReasonV1, type ShellInputActionV1 } from "../../../🎯️input-ledger/🟦️.ts";
import { focusWindowArgsV1, focusWindowBodyV1, focusWindowNoticeV1, planFocusWindowV1, windowKindIdsOfLayoutV1, type FocusWindowDeviceV1 } from "../../../🎯️focus-window/🟦️.ts";
import { spawnedGuestLayoutToShellV1, spawnedWindowInstanceIdV1 } from "../../../🪟️spawned-program/🟦️.ts";
import { withLocalizedWindowKindLabels } from "../../../🧱️built-node-stores/🟦️.ts";
import type { ShellCoreAfterShellUriAndDocuments } from "../../../🗄️shell-uri-documents/🟦️.ts";
import { selectUiDevice } from "../../../../🐚️Shell/🕹️shell-store/🟦️.ts";
import { resolveFrameworkLayoutSeed } from "../../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { resolveManifestLabel } from "../../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";

/** 🎯️ Plans and applies one `focusWindow`: raise the open window, or open the closed one as a root split at the right, activate it, move the keyboard focus into it and announce the outcome; a kind the app never declared, or one the presented device layout lacks without a usable stand-in, is refused with a warning notice. */
export function handleFocusWindowAction({ action, session, core, refuse, applied }: {
  readonly action: ShellInputActionV1;
  readonly session: NonNullable<ShellCoreAfterShellUriAndDocuments["session"]>;
  readonly core: ShellCoreAfterShellUriAndDocuments;
  readonly refuse: (reason: InputRefusalReasonV1, detail?: string, alreadyNotified?: boolean, diagnostic?: InputDiagnosticV1, draftDisposition?: InputDraftDispositionV1) => InputOutcomeV1;
  readonly applied: (commit?: InputCommitReceiptV1) => InputOutcomeV1;
}): InputOutcomeV1 {
  const args = focusWindowArgsV1(action.args);
  if (args === null) return refuse("view-state-unresolved", "focusWindow needs the argument windowKindId");
  const state = core.shellStateRef.current;
  const locale = core.uiLocaleRef.current as ShellLocale;
  const terminology = core.uiTerminologyRef.current;
  const device = selectUiDevice(state, core.measuredDevice) as FocusWindowDeviceV1;
  const spawnedId = core.focusedProgram?.spawnedId;
  if (spawnedId) {
    const entry = core.panel?.spawnedApps.find(candidate => candidate.id === spawnedId);
    const app = entry ? core.loadedPlugins.find(candidate => candidate.handle.pluginId === entry.pluginId)?.manifest.apps.find(candidate => candidate.id === entry.appId) : undefined;
    const workspace = entry ? core.spawnedWorkspacesRef.current.read(entry) : undefined;
    if (!entry || !app || !workspace) return refuse("view-state-unresolved", `spawned workspace=${spawnedId}`);
    const mounted = workspace.windows.map(window => ({ windowId: window.id, windowKindId: window.windowKindId }));
    const layouts = app.namedLayouts.map(layout => ({ id: layout.id, windowKindIds: windowKindIdsOfLayoutV1(layout.layout) }));
    const plan = planFocusWindowV1({ declaredKindIds: app.windowKinds.map(kind => kind.id), layouts, device, requested: args.windowKindId, fallback: args.fallback, mounted, activeWindowId: workspace.activeWindowId });
    const nameOf = (windowKindId: string, noticeLocale: ShellLocale): string => {
      const kind = app.windowKinds.find(candidate => candidate.id === windowKindId);
      return kind === undefined ? windowKindId : resolveManifestLabel(kind.label as LocalizedLabel | string, terminology, noticeLocale);
    };
    const notice = focusWindowNoticeV1(plan, nameOf, locale);
    core.showTransientNoticeRef.current(notice.text, notice.severity, notice.code);
    if (plan.outcome === "refused") return refuse("not-applied", `window kind ${plan.windowKindId} is unavailable`, true);
    const guestLayout = plan.outcome === "opened" ? dropWindow(workspace.layout, { kind: "window", windowKindId: plan.windowId }, { kind: "rootSplit", side: "right" }) : workspace.layout;
    const shellLayout = spawnedGuestLayoutToShellV1(entry.id, guestLayout, app.windowKinds);
    if (!shellLayout) return refuse("view-state-unresolved", "invalid spawned window layout");
    core.spawnedWorkspacesRef.current.replace(entry, workspace.generation, guestLayout, plan.windowId, workspace.nextWindowOrdinal);
    const shellWindowId = spawnedWindowInstanceIdV1(entry.id, plan.windowId);
    core.dispatch({ type: "SET_SHELL_LAYOUT", value: shellLayout });
    core.dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: shellWindowId });
    void focusWindowBodyV1(shellWindowId);
    return applied();
  }
  const base: WindowLayoutNode = state.layout.shellLayout ?? resolveFrameworkLayoutSeed(session.app.defaultLayout, withLocalizedWindowKindLabels(session.app.windowKinds), state.windowUi.appLabelsOverlay, terminology, core.uiLocaleRef.current).modeLayout;
  const extraInstances = core.extraWindowInstancesRef.current;
  const declaredKindIds = session.app.windowKinds.map((kind) => kind.id);
  const mounted = [...windowLayoutWindowIdsV1(base)].map((windowId) => ({ windowId, windowKindId: extraInstances.find((instance) => instance.id === windowId)?.windowKindId ?? windowId }));
  const layouts = session.app.namedLayouts.map((layout) => ({ id: layout.id, windowKindIds: windowKindIdsOfLayoutV1(layout.layout) }));
  const plan = planFocusWindowV1({ declaredKindIds, layouts, device, requested: args.windowKindId, fallback: args.fallback, mounted, activeWindowId: core.activeWindowIdRef.current });
  const nameOf = (windowKindId: string, noticeLocale: ShellLocale): string => {
    const kind = session.app.windowKinds.find((candidate) => candidate.id === windowKindId);
    return kind === undefined ? windowKindId : resolveManifestLabel(kind.label as LocalizedLabel | string, terminology, noticeLocale);
  };
  const notice = focusWindowNoticeV1(plan, nameOf, locale);
  core.showTransientNoticeRef.current(notice.text, notice.severity, notice.code);
  if (plan.outcome === "refused") return refuse("not-applied", `window kind ${plan.windowKindId} ${plan.reason === "undeclared" ? "is not declared by the app" : `is not part of the ${plan.device} layout`}`, true);
  if (plan.outcome === "opened") core.dispatch({ type: "SET_SHELL_LAYOUT", value: (current) => dropWindow(current ?? base, { kind: "window", windowKindId: extraInstances.find((instance) => instance.id === plan.windowId)?.windowKindId ?? plan.windowId, ...(extraInstances.some((instance) => instance.id === plan.windowId) ? { instanceId: plan.windowId } : {}) }, { kind: "rootSplit", side: "right" }) });
  core.dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: plan.windowId });
  void focusWindowBodyV1(plan.windowId);
  return applied();
}
