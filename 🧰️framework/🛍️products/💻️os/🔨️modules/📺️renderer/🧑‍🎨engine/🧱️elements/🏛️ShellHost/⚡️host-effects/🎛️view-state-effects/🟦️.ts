/** 🎛️ Route view changes from {@link ../🟦️.ts | useApplyHostEffects} to their owning app or window. */
import { shellDialogSessionIsCurrentV1 } from "../../🗨️dialog-origin/🟦️.ts";
import { type Effect } from "@semio-tech/framework";
import { type ActiveSession } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import type { ShellCoreAfterSpawnedSession } from "../../🛫️spawned-session/🟦️.ts";
import { appToolAnswerIsOvertakenV1 } from "../../🧰️tool-choice/🟦️.ts";
import { utilityAnswerIsOvertakenV1 } from "../../🎯️requested-utility/🙋️author-choice/🟦️.ts";

import { mountedProgramV1 } from "../../🖱️shell-actions/🧭️input-funnel/🎯️program-of-window/🟦️.ts";
import { focusedProgramKeyV1 } from "../../🪟️spawned-program/🟦️.ts";
import { resolveUtilities } from "../../../🛠️ShellHelpers/🌳️tree-windows/🟦️.tsx";

type ViewState = ActiveSession["viewState"];

/** 🧩️ Only a changed shared panel crosses from a spawned response into the primary view. */
export function applySpawnedPanelV1(primary: ViewState, before: ViewState, after: ViewState): ViewState {
  return before.panelJson === after.panelJson || primary.panelJson === after.panelJson ? primary : { ...primary, panelJson: after.panelJson };
}

type EffectHost = Pick<ShellCoreAfterSpawnedSession, "sessionRef" | "spawnedAppsRef" | "spawnedWorkspacesRef" | "extraWindowInstancesRef" | "mountedWindowIdsRef" | "toolRegisters">;

/** 🪪️ Resolve the live emitter again after each await, independently of shell focus. */
export function effectProgramV1(core: EffectHost, session: ActiveSession) {
  const { pluginId, app, instanceId } = session;
  const primary = shellDialogSessionIsCurrentV1(session, core.sessionRef.current);
  const spawned = primary ? undefined : core.spawnedAppsRef.current.find(entry => entry.pluginId === pluginId && entry.appId === app.id && entry.instanceId === instanceId);
  if (!primary && !spawned) return;
  const spawnedId = spawned?.id ?? null;
  const program = mountedProgramV1({
    session, spawnedId, extraInstances: core.extraWindowInstancesRef.current,
    spawnedWindows: spawned ? core.spawnedWorkspacesRef.current.read(spawned)?.windows ?? [] : null,
    mountedWindowIds: core.mountedWindowIdsRef.current,
  });
  const toolCell = core.toolRegisters.forApp(focusedProgramKeyV1({ pluginId, appId: app.id, instanceId, spawnedId }));
  return { ...program, toolCell };
}

type EffectProgram = NonNullable<ReturnType<typeof effectProgramV1>>;

/** 🧰️ Translate a guest window once for the host register and retain guest coordinates in the view. */
export function applySetActiveUtilityEffect({ program, writeUtilityRegister, activeWindowIdRef, effect, nextViewState, answeredSeq }: Pick<ShellCoreAfterSpawnedSession, "writeUtilityRegister" | "activeWindowIdRef"> & {
  readonly program: EffectProgram;
  readonly effect: Extract<Effect, Readonly<Record<"setActiveUtility", unknown>>>;
  readonly answeredSeq: number | null;
  readonly nextViewState: ActiveSession["viewState"];
}) {
  const { windowId, utilityId } = effect.setActiveUtility;
  const { app } = program.session;
  const instance = program.windows.find(window => window.id === windowId);
  const kind = app.windowKinds.find(candidate => candidate.id === instance?.windowKindId);
  if (!kind || (utilityId && !resolveUtilities(app, kind).some(utility => utility.id === utilityId))) return nextViewState;
  const hostId = program.hostId(windowId);
  if (utilityAnswerIsOvertakenV1(activeWindowIdRef, hostId, answeredSeq)) return nextViewState;
  if (writeUtilityRegister(hostId, utilityId || null, null).kind === "refused") return nextViewState;
  const addressed = nextViewState.windowId ? nextViewState.windowId === windowId : hostId === activeWindowIdRef.current;
  return {
    ...nextViewState,
    activeUtilityByWindowId: { ...nextViewState.activeUtilityByWindowId, [windowId]: utilityId || null },
    ...(addressed ? { activeUtilityId: utilityId || undefined } : {}),
  };
}

/** 🛠️ Publish a declared tool and report whether the emitting app's register changed. */
export function applySetActiveToolEffect({ program, writeToolRegister, effect, nextViewState, answeredSeq }: Pick<ShellCoreAfterSpawnedSession, "writeToolRegister"> & {
  readonly program: EffectProgram;
  readonly effect: Extract<Effect, Readonly<Record<"setActiveTool", unknown>>>;
  readonly answeredSeq: number | null;
  readonly nextViewState: ActiveSession["viewState"];
}) {
  if (appToolAnswerIsOvertakenV1(program.toolCell, answeredSeq)) return { viewState: nextViewState, changed: false };
  const { toolId } = effect.setActiveTool;
  if (toolId && !program.session.app.tools?.some(tool => tool.id === toolId)) return { viewState: nextViewState, changed: false };
  const previous = program.toolCell.read().value;
  const active = toolId || null;
  if (writeToolRegister(active, null, program.toolCell).kind === "refused") return { viewState: nextViewState, changed: false };
  return { viewState: { ...nextViewState, activeToolId: active ?? undefined }, changed: previous !== active };
}

/** 🪟️ The window a tool switch belongs to: the session's own, else the one commands address, else the program's first. */
export function toolNotificationWindowV1(own: string | undefined, command: string | undefined, windows: readonly { readonly id: string }[] | undefined): string | undefined {
  return own ?? command ?? windows?.[0]?.id;
}

/** 🧭️ Tells the exact window's program about a tool it switched itself, without re-entering the shell's tool toggling. */
export async function notifyProgramToolChange<T extends { readonly requestedEffects?: readonly Effect[] }>({ windowId, toolId, current, notify, apply }: {
  readonly windowId: string | undefined;
  readonly toolId: string;
  readonly current: () => boolean;
  readonly notify: (windowId: string, toolId: string) => Promise<T>;
  readonly apply: (response: T) => Promise<void>;
}): Promise<void> {
  if (!current()) return;
  if (!windowId) throw new Error("tool-notification.window-unresolved");
  const response = await notify(windowId, toolId);
  if (!current()) return;
  const effects = response.requestedEffects ?? [];
  const recursive = effects.some(effect => typeof effect !== "string" && "setActiveTool" in effect);
  await apply(recursive ? { ...response, requestedEffects: effects.filter(effect => typeof effect === "string" || !("setActiveTool" in effect)) } : response);
  if (recursive) throw new Error("tool-notification.recursive-effect");
}

/** 💬️ Opens an owned dialog when the effect's session is still the shown one. */
export function applyOpenDialogEffect({ shellStateRef, spawnedAppsRef, makeOwnedDialog, dispatch, effect, baseSession, effectOwner }: Pick<ShellCoreAfterSpawnedSession, "shellStateRef" | "spawnedAppsRef" | "makeOwnedDialog" | "dispatch"> & {
  readonly effect: Extract<Effect, Readonly<Record<"openDialog", unknown>>>;
  readonly baseSession: ActiveSession;
  readonly effectOwner: ReturnType<ShellCoreAfterSpawnedSession["captureEffectOwner"]>;
}) {
  const { dialogId, args } = effect.openDialog;
  const primary = shellDialogSessionIsCurrentV1(baseSession, shellStateRef.current.pluginRuntime.session);
  const spawned = primary ? undefined : spawnedAppsRef.current.find((entry) => entry.pluginId === baseSession.pluginId && entry.appId === baseSession.app.id && entry.instanceId === baseSession.instanceId);
  if (!primary && (spawned === undefined || effectOwner.source === null)) return;
  const target = spawned === undefined || effectOwner.source === null ? undefined : { origin: effectOwner.source, spawnedId: spawned.id };
  const value = makeOwnedDialog(dialogId, effectOwner.presentation, args as Record<string, unknown> | undefined, target, effectOwner.dialogWindow);
  if (value !== null) dispatch({ type: "OPEN_DIALOG", value });
}
