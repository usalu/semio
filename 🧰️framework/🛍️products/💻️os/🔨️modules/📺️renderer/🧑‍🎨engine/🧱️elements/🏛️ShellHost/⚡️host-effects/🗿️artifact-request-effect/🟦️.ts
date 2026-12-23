/** 🗿️ The `os.artifact.request` arm of the effect pass: answers a guest's artifact request through the host port and
 * dispatches the request's response action back onto the requesting instance.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | useApplyHostEffects}. */
import type { Effect } from "@semio-tech/framework";
import { answerArtifactRequestV1, releaseArtifactWatchesV1, type ArtifactAccessPortV1 } from "../../../../../../🔌️plugin/🗿️artifact-access/🟦️.ts";
import { makeEffectDispatchOne, type EffectInvocationSink } from "../../../🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts";
import { type ActiveSession } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { shellRequesterOwnerV1 } from "../../🗨️dialog-origin/🟦️.ts";
import type { ShellCoreAfterSpawnedSession } from "../../🛫️spawned-session/🟦️.ts";

const watches = new WeakMap<object, Map<string, () => void>>();

type Owner = ReturnType<ShellCoreAfterSpawnedSession["captureEffectOwner"]>;

/** 🧹️ Releases what requesters that no longer run here still hold: their watches and the sessions behind them. */
export function sweepArtifactWatchesV1({ loadedPluginsRef, sessionRef, spawnedAppsRef }: Pick<ShellCoreAfterSpawnedSession, "loadedPluginsRef" | "sessionRef" | "spawnedAppsRef">): void {
  const owned = watches.get(loadedPluginsRef);
  if (owned === undefined) return;
  const running = new Set([...(sessionRef.current == null ? [] : [sessionRef.current]), ...spawnedAppsRef.current].map((program) => `${program.pluginId}:${program.instanceId}`));
  releaseArtifactWatchesV1(owned, (owner) => !running.has(owner));
}

/** 🛎️ Starts one request; the port reports its own progress, so the effect pass moves on. Every answer is delivered
 * under the requester's owner as the shell is at that moment ({@link shellRequesterOwnerV1}). */
export function applyArtifactRequestEffect({ loadedPluginsRef, sessionRef, spawnedAppsRef, isCurrentEffectOwner, captureProgramEffectOwner, resolvedTargetViewState, catalog, port, effect, baseSession, applyResponseAs, effectOwner }: Pick<ShellCoreAfterSpawnedSession, "loadedPluginsRef" | "sessionRef" | "spawnedAppsRef" | "isCurrentEffectOwner" | "captureProgramEffectOwner" | "resolvedTargetViewState" | "catalog"> & {
  readonly port: ArtifactAccessPortV1 | undefined;
  readonly effect: Extract<Effect, Readonly<Record<"publishEvent", unknown>>>;
  readonly baseSession: ActiveSession;
  readonly applyResponseAs: (owner: Owner) => EffectInvocationSink;
  readonly effectOwner: Owner;
}): void {
  const pluginEntry = loadedPluginsRef.current.find((entry) => entry.handle.pluginId === baseSession.pluginId);
  if (!pluginEntry) return;
  const requester = (): Readonly<{ session: ActiveSession; owner: Owner }> | null => {
    const primary = sessionRef.current;
    const same = (other: { pluginId: string; instanceId: number }) => other.pluginId === baseSession.pluginId && other.instanceId === baseSession.instanceId;
    const session = primary != null && same(primary) ? primary : spawnedAppsRef.current.some(same) ? baseSession : null;
    if (session === null) return null;
    const owner = shellRequesterOwnerV1(effectOwner, captureProgramEffectOwner(session));
    return isCurrentEffectOwner(owner) ? { session, owner } : null;
  };
  const owned = watches.get(loadedPluginsRef) ?? new Map<string, () => void>();
  watches.set(loadedPluginsRef, owned);
  void answerArtifactRequestV1({
    payload: effect.publishEvent.payload,
    owner: `${baseSession.pluginId}:${baseSession.instanceId}`,
    capabilities: catalog.plugins.find((target) => target.pluginId === baseSession.pluginId)?.capabilities ?? [],
    port,
    watches: owned,
    reply: async (action, args) => {
      const now = requester();
      if (now === null) return false;
      await makeEffectDispatchOne(pluginEntry, now.session, applyResponseAs(now.owner), () => requester() !== null, resolvedTargetViewState)(action, args);
      return true;
    },
  }).then((answered) => {
    if (!answered) console.error(`[os-shell] artifact request of "${baseSession.pluginId}" is not a valid request`);
  }).catch((error) => console.error(`[os-shell] artifact request of "${baseSession.pluginId}" failed`, error));
}
