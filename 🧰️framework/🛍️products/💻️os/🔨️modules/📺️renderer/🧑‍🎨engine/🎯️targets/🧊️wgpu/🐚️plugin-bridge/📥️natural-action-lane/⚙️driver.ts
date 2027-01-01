import type { NaturalSourceLaneV1 } from "../../../../🧱️elements/🔌️PluginRuntime/📚️natural-source/🚪️runtime/🟦️.ts";
import type { WireTurnResult, WireVariant } from "../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
import type { ShardCommandIngressPage, ShardEventEnvelope } from "@semio-tech/framework-actor/shard-client/wire";
import type { WgpuNaturalLaneScopeV1 } from "./🟦️.ts";
import { watchWgpuNaturalIngressV1 } from "./📡️ingress.ts";

type Drive = Readonly<{
  observe: (turns: readonly WireTurnResult[]) => Promise<void>;
  takeAcknowledgements: () => readonly ShardEventEnvelope[];
  hostEffects: (turns: readonly WireTurnResult[]) => WireVariant[];
  owesASettle: (last: WireTurnResult | undefined) => boolean;
}>;
type Ports = Readonly<{
  actor: <T>(work: () => Promise<T>) => Promise<T>;
  submit: (events: readonly ShardEventEnvelope[], page?: ShardCommandIngressPage) => Promise<WireTurnResult>;
  accept: (turn: WireTurnResult) => Promise<readonly WireTurnResult[]>;
  drive: Drive;
  publish: (effects: WireVariant[]) => void;
  drain: () => void;
  limit: number;
}>;

/** 🎛️ Drives natural-source turns, typed acknowledgements and retained host effects under captured authority. */
export function createWgpuNaturalLaneV1(scope: WgpuNaturalLaneScopeV1 & { readonly seq: bigint }, ports: Ports): NaturalSourceLaneV1 {
  const owned = new WeakMap<object, WireTurnResult>();
  const published = new WeakSet<object>();
  const publish = (turns: readonly WireTurnResult[]) => {
    const fresh = turns.filter(turn => !published.has(turn));
    for (const turn of fresh) published.add(turn);
    const effects = ports.drive.hostEffects(fresh);
    ports.publish(effects);
    if (effects.some(effect => effect.tag === "spawn-job")) ports.drain();
  };
  const submit = (events: readonly ShardEventEnvelope[], page?: ShardCommandIngressPage) => ports.actor(async () => {
    scope.assertCurrent();
    const turn = await ports.submit(events, page);
    const observed = [turn, ...await ports.accept(turn)];
    scope.assertCurrent();
    await ports.drive.observe(observed);
    if (observed.some(value => value.commandIngress?.tag === "fault")) throw new Error("natural-source.command-ingress-fault");
    return observed;
  });
  return {
    seq: scope.seq,
    watch: observe => watchWgpuNaturalIngressV1(scope.actorId, observe),
    turn: async (events, page) => {
      const observed = await submit(events, page);
      publish(observed);
      const projected = observed.map(turn => {
        const uiPatches = turn.uiPatches.map(patch => {
          if (!patch.surface) return { ...patch, surface: undefined };
          const raw = patch.surface.instance;
          const instance = typeof raw === "bigint" ? Number(raw) : raw;
          if (instance !== undefined && (!Number.isSafeInteger(instance) || instance < 0 || (typeof raw === "bigint" && BigInt(instance) !== raw))) throw new Error("natural-source.ui-instance");
          return { ...patch, surface: { ...patch.surface, instance } };
        });
        const result = { ...turn, uiPatches };
        owned.set(result, turn);
        return result;
      });
      return { observed: projected, acknowledgements: ports.drive.takeAcknowledgements() };
    },
    settle: async (turns, acknowledgements) => {
      const all: WireTurnResult[] = turns.map(turn => {
        const original = owned.get(turn);
        if (!original) throw new Error("natural-source.foreign-turn");
        return original;
      });
      let pending = acknowledgements;
      for (let count = 0; pending.length > 0; count++) {
        if (count >= ports.limit) throw new Error("natural-source.ack-stalled");
        all.push(...await submit(pending));
        pending = ports.drive.takeAcknowledgements();
      }
      publish(all);
      if (ports.drive.owesASettle(all.at(-1))) ports.drain();
    },
  };
}
