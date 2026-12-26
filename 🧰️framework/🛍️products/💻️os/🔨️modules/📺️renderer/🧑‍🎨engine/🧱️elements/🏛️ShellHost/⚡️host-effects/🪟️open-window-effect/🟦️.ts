/** 🪟️ The `openWindow` host effect: opens the requested window kind in the current layout, or raises the window that already shows it, and dispatches the request's seeding action to that window.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | useApplyHostEffects}; the window itself is placed, focused and announced exactly like `focusWindow`. */
import { type Effect } from "@semio-tech/framework";
import { type ActiveSession } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import type { EffectInvocationSink } from "../../../🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts";
import { shellLabelTextV1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🆔️action-ids/🟦️.ts";
import { openWindowRequestV1, openWindowSeedArgsV1 } from "../../🎯️focus-window/🟦️.ts";
import { applyFocusWindowV1 } from "../../🖱️shell-actions/🧭️input-funnel/🎯️focus-window/🟦️.ts";
import type { useShellActions } from "../../🖱️shell-actions/🟦️.ts";
import type { ShellCoreAfterSpawnedSession } from "../../🛫️spawned-session/🟦️.ts";
import { applyDispatchActionEffect } from "../🔁️dispatch-media-and-extension-effects/🟦️.ts";

/** 🚪️ Applies one `openWindow` of the primary or a spawned program; a window it newly opens is noted like a window opened by hand, so it closes and replays the same way. */
export function applyOpenWindowEffect({ core, effect, baseSession, applyDeferredResponse, effectOwner }: {
  readonly core: ShellCoreAfterSpawnedSession;
  readonly effect: Extract<Effect, Readonly<Record<"openWindow", unknown>>>;
  readonly baseSession: ActiveSession;
  readonly applyDeferredResponse: EffectInvocationSink;
  readonly effectOwner: ReturnType<ShellCoreAfterSpawnedSession["captureEffectOwner"]>;
}): void {
  const { req, kind, params } = effect.openWindow;
  const owns = (program: { readonly pluginId: string; readonly instanceId: number } | null | undefined): boolean => program?.pluginId === baseSession.pluginId && program.instanceId === baseSession.instanceId;
  const spawned = core.hostMode ? core.panel?.spawnedApps.find(owns) : undefined;
  if (!spawned && !owns(core.sessionRef.current)) {
    console.warn(`[os-shell] openWindow "${kind}" dropped: "${baseSession.pluginId}" presents no windows`);
    return;
  }
  const request = openWindowRequestV1(kind, params);
  const focused = applyFocusWindowV1({ core, session: baseSession, spawnedId: spawned?.id ?? null, windowKindId: request.windowKindId, fallback: request.fallback });
  if (focused.outcome === "refused") return;
  if (focused.outcome === "opened") {
    const { noteShellCommand } = core as ShellCoreAfterSpawnedSession & Pick<ReturnType<typeof useShellActions>, "noteShellCommand">;
    void noteShellCommand("shell.windowSplit", shellLabelTextV1("ui.shellCommand.windowSplit"), { windowKindId: focused.windowKindId, instanceId: focused.windowId });
  }
  if (request.seed === undefined) return;
  applyDispatchActionEffect({
    loadedPluginsRef: core.loadedPluginsRef,
    sessionWorkRef: core.sessionWorkRef,
    awaitOperationSettle: core.awaitOperationSettle,
    documentLoadGateRef: core.documentLoadGateRef,
    isCurrentEffectOwner: core.isCurrentEffectOwner,
    resolvedTargetViewState: core.resolvedTargetViewState,
    effect: { dispatchAction: { req, action: request.seed.action, args: openWindowSeedArgsV1(request.seed.args, focused.guestWindowId, focused.windowKindId), delayMs: 0 } },
    baseSession,
    applyDeferredResponse,
    effectOwner,
  });
}
