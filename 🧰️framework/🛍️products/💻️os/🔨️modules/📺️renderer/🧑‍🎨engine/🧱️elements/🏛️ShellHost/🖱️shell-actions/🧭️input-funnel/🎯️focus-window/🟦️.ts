/** 🎯️ The shell-intercepted `focusWindow` action of the input funnel: opens the window kind when it is closed, raises it, moves the keyboard focus into it and announces it politely (the transient notice is a live `status` region) in the interface language.
 *
 * 🧱️ Child module of {@link ../../🟦️.ts | useShellActions}; the planning is the pure {@link ../../../🎯️focus-window/🟦️.ts | focus-window} module the language-agnostic fixture drives. */
import { type LocalizedLabel, type ShellLocale, windowLayoutWindowIdsV1 } from "@semio-tech/framework";
import type { WindowLayoutNode } from "@semio-tech/ui-layout";
import { type InputCommitReceiptV1, type InputDiagnosticV1, type InputDraftDispositionV1, type InputOutcomeV1, type InputRefusalReasonV1, type ShellInputActionV1 } from "../../../🎯️input-ledger/🟦️.ts";
import { focusWindowArgsV1, focusWindowBodyV1, focusWindowNoticeV1, openedWindowLayoutV1, planFocusWindowV1, windowKindIdsOfLayoutV1, type FocusWindowDeviceV1 } from "../../../🎯️focus-window/🟦️.ts";
import { spawnedGuestLayoutToShellV1, spawnedWindowInstanceIdV1 } from "../../../🪟️spawned-program/🟦️.ts";
import { withLocalizedWindowKindLabels } from "../../../🧱️built-node-stores/🟦️.ts";
import type { ShellCoreAfterShellUriAndDocuments } from "../../../🗄️shell-uri-documents/🟦️.ts";
import type { ShellCoreAfterSpawnedSession } from "../../../🛫️spawned-session/🟦️.ts";
import type { ActiveSession } from "../../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { selectUiDevice } from "../../../../🐚️Shell/🕹️shell-store/🟦️.ts";
import { resolveFrameworkLayoutSeed } from "../../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { resolveManifestLabel } from "../../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";

/** 🪟️ What {@link applyFocusWindowV1} did: the window now in front under its shell and guest ids, or why none is. */
export type FocusWindowAppliedV1 =
  | Readonly<{ outcome: "raised" | "opened"; windowId: string; guestWindowId: string; windowKindId: string }>
  | Readonly<{ outcome: "refused"; reason: "view-state-unresolved" | "not-applied"; detail: string; notified: boolean }>;

/** 🎯️ Plans and applies one focus of a window kind: raise the open window, or open the closed one as a root split at the right of the current layout, activate it, move the keyboard focus into it and announce the outcome; a kind the app never declared, or one the presented device layout lacks without a usable stand-in, is refused with a warning notice. */
export function applyFocusWindowV1({ core, session, spawnedId, windowKindId: requested, fallback }: {
  readonly core: ShellCoreAfterSpawnedSession;
  readonly session: ActiveSession;
  readonly spawnedId: string | null;
  readonly windowKindId: string;
  readonly fallback: string | undefined;
}): FocusWindowAppliedV1 {
  const state = core.shellStateRef.current;
  const locale = core.uiLocaleRef.current as ShellLocale;
  const terminology = core.uiTerminologyRef.current;
  const device = selectUiDevice(state, core.measuredDevice) as FocusWindowDeviceV1;
  if (spawnedId) {
    const entry = core.panel?.spawnedApps.find(candidate => candidate.id === spawnedId);
    const app = entry ? core.loadedPlugins.find(candidate => candidate.handle.pluginId === entry.pluginId)?.manifest.apps.find(candidate => candidate.id === entry.appId) : undefined;
    const workspace = entry ? core.spawnedWorkspacesRef.current.read(entry) : undefined;
    if (!entry || !app || !workspace) return { outcome: "refused", reason: "view-state-unresolved", detail: `spawned workspace=${spawnedId}`, notified: false };
    const mounted = workspace.windows.map(window => ({ windowId: window.id, windowKindId: window.windowKindId }));
    const layouts = app.namedLayouts.map(layout => ({ id: layout.id, windowKindIds: windowKindIdsOfLayoutV1(layout.layout) }));
    const plan = planFocusWindowV1({ declaredKindIds: app.windowKinds.map(kind => kind.id), layouts, device, requested, fallback, mounted, activeWindowId: workspace.activeWindowId });
    const nameOf = (windowKindId: string, noticeLocale: ShellLocale): string => {
      const kind = app.windowKinds.find(candidate => candidate.id === windowKindId);
      return kind === undefined ? windowKindId : resolveManifestLabel(kind.label as LocalizedLabel | string, terminology, noticeLocale);
    };
    const notice = focusWindowNoticeV1(plan, nameOf, locale);
    core.showTransientNoticeRef.current(notice.text, notice.severity, notice.code);
    if (plan.outcome === "refused") return { outcome: "refused", reason: "not-applied", detail: `window kind ${plan.windowKindId} is unavailable`, notified: true };
    const guestLayout = plan.outcome === "opened" ? openedWindowLayoutV1(workspace.layout, { kind: "window", windowKindId: plan.windowId }, resolveFrameworkLayoutSeed(app.defaultLayout, withLocalizedWindowKindLabels(app.windowKinds), state.windowUi.appLabelsOverlay, terminology, core.uiLocaleRef.current).modeLayout) : workspace.layout;
    const shellLayout = spawnedGuestLayoutToShellV1(entry.id, guestLayout, app.windowKinds);
    if (!shellLayout) return { outcome: "refused", reason: "view-state-unresolved", detail: "invalid spawned window layout", notified: false };
    core.spawnedWorkspacesRef.current.replace(entry, workspace.generation, guestLayout, plan.windowId, workspace.nextWindowOrdinal);
    const shellWindowId = spawnedWindowInstanceIdV1(entry.id, plan.windowId);
    core.dispatch({ type: "SET_SHELL_LAYOUT", value: shellLayout });
    core.dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: shellWindowId });
    void focusWindowBodyV1(shellWindowId);
    return { outcome: plan.outcome, windowId: shellWindowId, guestWindowId: plan.windowId, windowKindId: plan.windowKindId };
  }
  const declaredLayout = resolveFrameworkLayoutSeed(session.app.defaultLayout, withLocalizedWindowKindLabels(session.app.windowKinds), state.windowUi.appLabelsOverlay, terminology, core.uiLocaleRef.current).modeLayout;
  const base: WindowLayoutNode = state.layout.shellLayout ?? declaredLayout;
  const extraInstances = core.extraWindowInstancesRef.current;
  const declaredKindIds = session.app.windowKinds.map((kind) => kind.id);
  const mounted = [...windowLayoutWindowIdsV1(base)].map((windowId) => ({ windowId, windowKindId: extraInstances.find((instance) => instance.id === windowId)?.windowKindId ?? windowId }));
  const layouts = session.app.namedLayouts.map((layout) => ({ id: layout.id, windowKindIds: windowKindIdsOfLayoutV1(layout.layout) }));
  const plan = planFocusWindowV1({ declaredKindIds, layouts, device, requested, fallback, mounted, activeWindowId: core.activeWindowIdRef.current });
  const nameOf = (windowKindId: string, noticeLocale: ShellLocale): string => {
    const kind = session.app.windowKinds.find((candidate) => candidate.id === windowKindId);
    return kind === undefined ? windowKindId : resolveManifestLabel(kind.label as LocalizedLabel | string, terminology, noticeLocale);
  };
  const notice = focusWindowNoticeV1(plan, nameOf, locale);
  core.showTransientNoticeRef.current(notice.text, notice.severity, notice.code);
  if (plan.outcome === "refused") return { outcome: "refused", reason: "not-applied", detail: `window kind ${plan.windowKindId} ${plan.reason === "undeclared" ? "is not declared by the app" : `is not part of the ${plan.device} layout`}`, notified: true };
  if (plan.outcome === "opened") core.dispatch({ type: "SET_SHELL_LAYOUT", value: (current) => windowLayoutWindowIdsV1(current ?? base).has(plan.windowId) ? current : openedWindowLayoutV1(current ?? base, { kind: "window", windowKindId: extraInstances.find((instance) => instance.id === plan.windowId)?.windowKindId ?? plan.windowId, ...(extraInstances.some((instance) => instance.id === plan.windowId) ? { instanceId: plan.windowId } : {}) }, declaredLayout) });
  core.dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: plan.windowId });
  void focusWindowBodyV1(plan.windowId);
  return { outcome: plan.outcome, windowId: plan.windowId, guestWindowId: plan.windowId, windowKindId: plan.windowKindId };
}

/** 🎯️ The `focusWindow` input: {@link applyFocusWindowV1} on the focused program. */
export function handleFocusWindowAction({ action, session, core, refuse, applied }: {
  readonly action: ShellInputActionV1;
  readonly session: NonNullable<ShellCoreAfterShellUriAndDocuments["session"]>;
  readonly core: ShellCoreAfterShellUriAndDocuments;
  readonly refuse: (reason: InputRefusalReasonV1, detail?: string, alreadyNotified?: boolean, diagnostic?: InputDiagnosticV1, draftDisposition?: InputDraftDispositionV1) => InputOutcomeV1;
  readonly applied: (commit?: InputCommitReceiptV1) => InputOutcomeV1;
}): InputOutcomeV1 {
  const args = focusWindowArgsV1(action.args);
  if (args === null) return refuse("view-state-unresolved", "focusWindow needs the argument windowKindId");
  const outcome = applyFocusWindowV1({ core, session, spawnedId: core.focusedProgram?.spawnedId ?? null, windowKindId: args.windowKindId, fallback: args.fallback });
  return outcome.outcome === "refused" ? refuse(outcome.reason, outcome.detail, outcome.notified) : applied();
}
