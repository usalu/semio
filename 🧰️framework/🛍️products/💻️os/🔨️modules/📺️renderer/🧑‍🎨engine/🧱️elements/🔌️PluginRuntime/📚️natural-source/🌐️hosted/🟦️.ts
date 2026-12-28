/** 🌐️ Sends an action's file into the verified actor of a server-hosted document: the same pages as the local route, carried as authenticated actor actions to the actor's one instance, 0, whatever the shell calls its session. */
import type { BrowserActorActionResultV1, BrowserActorNaturalSourceStepV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import type { ShardNaturalSourceDeclaration } from "@semio-tech/framework/actor/shard-client/wire";
import { NaturalSourceErrorV1, streamNaturalSourceV1, type NaturalSourceActionV1, type NaturalSourceControlV1, type NaturalSourceCrossingV1, type NaturalSourceFileV1 } from "../🟦️.ts";

export type HostedNaturalSourcePortsV1 = Readonly<{
  cross: (step: BrowserActorNaturalSourceStepV1) => Promise<BrowserActorActionResultV1>;
  publish: (result: BrowserActorActionResultV1) => Promise<unknown>;
  yieldTurn: () => Promise<void>;
  now: () => number;
}>;

let lastTransferSequence = 0n;

export function createHostedNaturalSourceSenderV1(ports: HostedNaturalSourcePortsV1) {
  return async (_sessionInstanceId: number, declaration: ShardNaturalSourceDeclaration, action: NaturalSourceActionV1, file: NaturalSourceFileV1, control: NaturalSourceControlV1): Promise<void> => {
    const clockSequence = BigInt(Math.floor(ports.now())) * 1024n;
    const seq = (clockSequence > lastTransferSequence ? clockSequence : lastTransferSequence) + 1n;
    lastTransferSequence = seq;
    const cross = async ({ events, page }: NaturalSourceCrossingV1) => {
      const pages = page ? [{ cursor: page.cursor, bytes: page.bytes }, ...(page.following ?? [])] : [];
      const result = await ports.cross({ kind: "natural-source", seq: seq.toString(), events, pages });
      if (result.mutationCount > 0 || result.hostEffects.length > 0 || result.historyPatches.length > 0) await ports.publish(result);
      return result.naturalSourceReceipt?.ingress;
    };
    const outcome = await streamNaturalSourceV1({ instanceId: 0, seq, declaration, action, file, signal: control.signal, progress: control.progress, notice: control.notice }, { cross, yieldTurn: ports.yieldTurn, now: ports.now });
    if (outcome !== "completed") throw new NaturalSourceErrorV1("refused");
  };
}
