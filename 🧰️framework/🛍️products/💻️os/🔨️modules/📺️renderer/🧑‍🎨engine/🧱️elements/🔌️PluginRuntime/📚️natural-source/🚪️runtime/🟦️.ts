/** 🚪️ The plugin handle's two natural source calls: open a fresh instance from a file, or send a file to a live instance's action. */
import { createNaturalSourceReceiptsV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import type { ShardEventEnvelope, ShardNaturalSourceDeclaration } from "@semio-tech/framework/actor/shard-client/wire";
import { compactAcknowledgedTurns } from "../../🔁️turn-settle/📥️acknowledged/🟦️.ts";
import type { WireTurnResult } from "../../🪝️wire-codec/🟦️.ts";
import { NaturalSourceErrorV1, streamNaturalSourceV1, type NaturalSourceActionV1, type NaturalSourceControlV1, type NaturalSourceCrossingV1, type NaturalSourceFileV1, type NaturalSourceIngressV1 } from "../🟦️.ts";

const SETTLE_TURNS = 32;

/** 🛣️ One instance's held command lane. */
export type NaturalSourceLaneV1 = Readonly<{
  seq: bigint;
  /** 👀️ Reports the command ingress of every turn of the instance, whoever asked for it, until the returned call. */
  watch?: (observe: (ingress: NaturalSourceIngressV1) => void) => () => void;
  turn: (events: readonly ShardEventEnvelope[], page: NaturalSourceCrossingV1["page"]) => Promise<Readonly<{ observed: readonly WireTurnResult[]; acknowledgements: readonly ShardEventEnvelope[] }>>;
  settle: (turns: WireTurnResult[], acknowledgements: readonly ShardEventEnvelope[]) => Promise<void>;
}>;

export type NaturalSourceRuntimePortsV1 = Readonly<{
  openInstance: (appId: string, declaration: ShardNaturalSourceDeclaration, extent: number) => Promise<number>;
  destroyInstance: (instanceId: number) => Promise<void>;
  holdLane: <T>(instanceId: number, run: (lane: NaturalSourceLaneV1) => Promise<T>) => Promise<T>;
  yieldTurn: () => Promise<void>;
  now: () => number;
}>;

export function createNaturalSourceRuntimeV1(ports: NaturalSourceRuntimePortsV1) {
  const transfer = (instanceId: number, declaration: ShardNaturalSourceDeclaration, file: NaturalSourceFileV1, control: NaturalSourceControlV1, action?: NaturalSourceActionV1) =>
    ports.holdLane(instanceId, async (lane) => {
      const turns: WireTurnResult[] = [];
      let acknowledgements: readonly ShardEventEnvelope[] = [];
      const settle = async (): Promise<void> => {
        if (turns.length === 0 && acknowledgements.length === 0) return;
        const pending = acknowledgements;
        acknowledgements = [];
        await lane.settle(turns.splice(0), pending);
      };
      const receipts = createNaturalSourceReceiptsV1(lane.seq);
      const unwatch = lane.watch?.(receipts.keep);
      const cross = async (crossing: NaturalSourceCrossingV1): Promise<NaturalSourceIngressV1> => {
        const run = async (events: readonly ShardEventEnvelope[], page: NaturalSourceCrossingV1["page"]) => {
          const answer = await lane.turn(events, page);
          acknowledgements = answer.acknowledgements;
          const collected = turns.length;
          turns.push(...answer.observed);
          compactAcknowledgedTurns(turns, collected);
          if (turns.length >= SETTLE_TURNS) await settle();
          return answer;
        };
        if (crossing.page) while (acknowledgements.length > 0) await run(acknowledgements, undefined);
        const answer = await run([...acknowledgements, ...crossing.events], crossing.page);
        for (const turn of answer.observed) receipts.keep(turn.commandIngress);
        return receipts.take() ?? answer.observed.findLast((turn) => turn.commandIngress?.tag === "backpressure")?.commandIngress;
      };
      try {
        return await streamNaturalSourceV1(
          { instanceId, seq: lane.seq, declaration, action, file, signal: control.signal, progress: control.progress, notice: control.notice },
          { cross, yieldTurn: ports.yieldTurn, now: ports.now, kept: receipts.take },
        );
      } finally {
        unwatch?.();
        await settle();
      }
    });
  return {
    /** 📚️ The new instance holding the file, or `null` when the guest does not admit a paged source. */
    openNaturalSource: async (appId: string, declaration: ShardNaturalSourceDeclaration, file: NaturalSourceFileV1, control: NaturalSourceControlV1): Promise<number | null> => {
      control.signal.throwIfAborted();
      let instanceId: number;
      try {
        instanceId = await ports.openInstance(appId, declaration, file.size);
      } catch (error) {
        control.signal.throwIfAborted();
        console.warn("[natural-source] the guest did not open for a paged source", error);
        return null;
      }
      try {
        if ((await transfer(instanceId, declaration, file, control)) === "completed") return instanceId;
      } catch (error) {
        await ports.destroyInstance(instanceId).catch((closing: unknown) => console.warn("[natural-source] the refused instance could not be closed", closing));
        throw error;
      }
      await ports.destroyInstance(instanceId);
      return null;
    },
    /** 📚️ Sends the file an action asked for to a live instance. */
    sendNaturalSourceAction: async (instanceId: number, declaration: ShardNaturalSourceDeclaration, action: NaturalSourceActionV1, file: NaturalSourceFileV1, control: NaturalSourceControlV1): Promise<void> => {
      if ((await transfer(instanceId, declaration, file, control, action)) !== "completed") throw new NaturalSourceErrorV1("refused");
    },
  };
}
