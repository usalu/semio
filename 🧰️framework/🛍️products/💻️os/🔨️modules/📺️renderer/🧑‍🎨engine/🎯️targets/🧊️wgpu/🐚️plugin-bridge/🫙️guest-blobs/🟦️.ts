/** 🫙️ The wgpu web host of a guest's `blob-write` and `blob-load`, the twin of the React host: blob effects leave a turn's
 * result before anything else reads it and are answered on the instance that raised them through its completion door. */
import { answerGuestBlob, guestBlobStore, isGuestBlobEffect, type GuestBlobEffect, type GuestBlobStore } from "../../../../🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/guest-blob-effect.ts";

export type WgpuGuestBlobOwner = Readonly<{
  /** 🧭️ The instance `actorId` belongs to, `undefined` when it is not this plugin's. */
  instanceOf: (actorId: string) => number | undefined;
  complete: (instanceId: number, req: bigint, outcome: Awaited<ReturnType<typeof answerGuestBlob>>) => Promise<void>;
  report: (instanceId: number, error: unknown) => void;
}>;

const owners = new Map<string, WgpuGuestBlobOwner>();

/** 🔌️ The completion door of one loaded plugin; loading it again replaces it. */
export function registerWgpuGuestBlobOwner(pluginId: string, owner: WgpuGuestBlobOwner): () => void {
  owners.set(pluginId, owner);
  return () => { if (owners.get(pluginId) === owner) owners.delete(pluginId); };
}

/** ✂️ Serves the blob effects of one turn of `actorId` and answers the turn without them. */
export function takeWgpuGuestBlobEffects<Turn extends { readonly effects: readonly { readonly tag?: string; readonly val?: unknown }[] }>(actorId: string, turn: Turn, store: () => GuestBlobStore = guestBlobStore): Turn {
  if (!turn.effects.some(isGuestBlobEffect)) return turn;
  for (const [pluginId, owner] of owners) {
    const instanceId = owner.instanceOf(actorId);
    if (instanceId === undefined) continue;
    for (const effect of turn.effects.filter(isGuestBlobEffect) as readonly GuestBlobEffect[]) {
      void answerGuestBlob(store(), `guest:${pluginId}`, effect)
        .then((outcome) => owner.complete(instanceId, effect.val.req, outcome))
        .catch((error) => owner.report(instanceId, error));
    }
    return { ...turn, effects: turn.effects.filter((effect) => !isGuestBlobEffect(effect)) };
  }
  return turn;
}
