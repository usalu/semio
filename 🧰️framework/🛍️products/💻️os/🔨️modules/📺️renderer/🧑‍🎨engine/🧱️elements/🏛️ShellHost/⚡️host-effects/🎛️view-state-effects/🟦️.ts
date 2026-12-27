/** 🎛️ The host effects that change the shell view state: active utility, active tool and dialog opening.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | useApplyHostEffects}: each function is one effect arm of the `applyHostEffects` pass, moved verbatim. */
import { toolChoiceV1 } from "../../🧰️tool-choice/🟦️.ts";
import { shellDialogSessionIsCurrentV1 } from "../../🗨️dialog-origin/🟦️.ts";
import { type Effect } from "@semio-tech/framework";
import { type ActiveSession } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import type { ShellCoreAfterSpawnedSession } from "../../🛫️spawned-session/🟦️.ts";
import { utilityAnswerIsOvertakenV1 } from "../../🎯️requested-utility/🙋️author-choice/🟦️.ts";

/** 🧰️ Mirrors a program's utility switch into the host registers and the follow-up view state, unless the author chose anew after the input it answers. */
export function applySetActiveUtilityEffect({ writeUtilityRegister, activeWindowIdRef, effect, nextViewState, answeredSeq }: Pick<ShellCoreAfterSpawnedSession, "writeUtilityRegister" | "activeWindowIdRef"> & {
  readonly effect: Extract<Effect, Readonly<Record<"setActiveUtility", unknown>>>;
  readonly answeredSeq: number | null;
  readonly nextViewState: ActiveSession["viewState"];
  readonly inputSeq: number | null;
}) {
  const { windowId, utilityId } = effect.setActiveUtility;
  if (answeredSeq !== null && toolChoiceV1.outdated(windowId, utilityId, answeredSeq)) return nextViewState;
  if (utilityAnswerIsOvertakenV1(activeWindowIdRef, windowId, answeredSeq)) return nextViewState;
  writeUtilityRegister(windowId, utilityId || null, null);
  if (windowId === activeWindowIdRef.current) nextViewState = { ...nextViewState, activeUtilityId: utilityId || undefined };
  return nextViewState;
}

/** 🛠️ Mirrors a program's tool switch into the host registers and the follow-up view state. */
export function applySetActiveToolEffect({ writeToolRegister, effect, nextViewState }: Pick<ShellCoreAfterSpawnedSession, "writeToolRegister"> & {
  readonly effect: Extract<Effect, Readonly<Record<"setActiveTool", unknown>>>;
  readonly nextViewState: ActiveSession["viewState"];
}) {
  const { toolId } = effect.setActiveTool;
  writeToolRegister(toolId || null, null);
  nextViewState = { ...nextViewState, activeToolId: toolId || undefined };
  return nextViewState;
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
export function applyOpenDialogEffect({ shellStateRef, spawnedAppsRef, makeOwnedDialog, liveDialogRef, dispatch, effect, baseSession, effectOrigin }: Pick<ShellCoreAfterSpawnedSession, "shellStateRef" | "spawnedAppsRef" | "makeOwnedDialog" | "liveDialogRef" | "dispatch"> & {
  readonly effect: Extract<Effect, Readonly<Record<"openDialog", unknown>>>;
  readonly baseSession: ActiveSession;
  readonly effectOrigin: ReturnType<ShellCoreAfterSpawnedSession["captureEffectOwner"]>["presentation"];
}) {
  const { dialogId, args } = effect.openDialog;
  const primary = shellDialogSessionIsCurrentV1(baseSession, shellStateRef.current.pluginRuntime.session);
  const spawned = primary || (spawnedAppsRef.current ?? []).some((entry) => entry.pluginId === baseSession.pluginId && entry.appId === baseSession.app.id && entry.instanceId === baseSession.instanceId);
  if (!spawned) return;
  const value = makeOwnedDialog(dialogId, effectOrigin, args as Record<string, unknown> | undefined, primary ? undefined : baseSession.app);
  if (value !== null) {
    liveDialogRef.current = value;
    dispatch({ type: "SET_DIALOG", value });
  }
}
