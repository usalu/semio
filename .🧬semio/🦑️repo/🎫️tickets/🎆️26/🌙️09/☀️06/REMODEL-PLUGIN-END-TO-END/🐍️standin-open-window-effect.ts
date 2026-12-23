/** 🪟️ Stand-in for `ShellHost/⚡️host-effects/🪟️open-window-effect`: opens or raises the window a program asks for, then seeds it. */
import { type Effect } from "@semio-tech/framework";
import { makeEffectDispatchOne, type EffectInvocationSink } from "../../../🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts";
import { scheduleDispatchAction } from "../../../🛠️ShellHelpers/🎞️media-import/🟦️.ts";
import { type ActiveSession } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { dispatchAfterDocumentLoadV1 } from "../../⏳️document-load-gate/🟦️.ts";
import { openWindowRequestV1, openWindowSeedArgsV1 } from "../../🎯️focus-window/🟦️.ts";
import { applyFocusWindowV1 } from "../../🖱️shell-actions/🧭️input-funnel/🎯️focus-window/🟦️.ts";
import type { ShellCoreAfterSpawnedSession } from "../../🛫️spawned-session/🟦️.ts";

export function applyOpenWindowEffect({ core, effect, baseSession, applyDeferredResponse, effectOwner }: {
  readonly core: ShellCoreAfterSpawnedSession;
  readonly effect: Extract<Effect, Readonly<Record<"openWindow", unknown>>>;
  readonly baseSession: ActiveSession;
  readonly applyDeferredResponse: EffectInvocationSink;
  readonly effectOwner: ReturnType<ShellCoreAfterSpawnedSession["captureEffectOwner"]>;
}): void {
  const request = openWindowRequestV1(effect.openWindow.kind, effect.openWindow.params);
  const spawned = core.panel?.spawnedApps.find((entry) => entry.pluginId === baseSession.pluginId && entry.instanceId === baseSession.instanceId);
  const outcome = applyFocusWindowV1({ core, session: baseSession, spawnedId: spawned?.id ?? null, windowKindId: request.windowKindId, fallback: request.fallback });
  const seed = request.seed;
  const pluginEntry = core.loadedPluginsRef.current.find((entry) => entry.handle.pluginId === baseSession.pluginId);
  if (outcome.outcome === "refused" || !seed || !pluginEntry) return;
  const current = () => core.isCurrentEffectOwner(effectOwner);
  const dispatch = makeEffectDispatchOne(pluginEntry, baseSession, applyDeferredResponse, current, core.resolvedTargetViewState, { causedBy: effectOwner.inputSeq, windowId: outcome.guestWindowId });
  scheduleDispatchAction(seed.action, openWindowSeedArgsV1(seed.args, outcome.guestWindowId, outcome.windowKindId), 0, async (action, args) => {
    if (current()) await dispatchAfterDocumentLoadV1(core.documentLoadGateRef.current, baseSession.pluginId, baseSession.instanceId, current, () => dispatch(action, args), () => false);
  });
}
