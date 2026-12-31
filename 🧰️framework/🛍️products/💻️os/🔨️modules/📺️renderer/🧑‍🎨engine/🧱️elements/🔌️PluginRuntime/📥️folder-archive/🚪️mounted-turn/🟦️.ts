/** 🚪️ Owns folder ingress replies while the renderer holds the target actor's command lane. */
import { shellFolderArchiveReplyBytes, wireTurnStatusTag } from "@semio-tech/framework-actor/wire-turn/turn-result";
import type { ShardEventEnvelope } from "@semio-tech/framework/actor/shard-client/wire";
import { decodeFolderArchiveLoadReplyV1, encodeFolderArchiveLoadRequestV1, type FolderArchiveLoadReplyV1, type FolderArchiveLoadRequestV1 } from "../../../../../../📡️spr/🧵️channel/📦️archive/🛬️ingress/📥️folder-load/🟦️.ts";
import type { NaturalSourceLaneV1 } from "../../📚️natural-source/🚪️runtime/🟦️.ts";
import { compactAcknowledgedTurns } from "../../🔁️turn-settle/📥️acknowledged/🟦️.ts";
import type { WireTurnResult } from "../../🪝️wire-codec/🟦️.ts";
import { transferFolderArchiveV1, type FolderArchiveSourceV1 } from "../🟦️.ts";

const SETTLE_TURNS = 32;

/** 📥️ A folder-specific exchange over the shared mounted turn lane. */
export async function transferMountedFolderArchiveV1(
  lane: NaturalSourceLaneV1,
  instance: number,
  source: FolderArchiveSourceV1,
  signal: AbortSignal,
  yieldTurn: () => Promise<void>,
  progress?: (received: number, total: number) => void,
): Promise<bigint> {
  const turns: WireTurnResult[] = [];
  let acknowledgements: readonly ShardEventEnvelope[] = [];
  const settle = async (): Promise<void> => {
    if (turns.length === 0 && acknowledgements.length === 0) return;
    const pending = acknowledgements;
    acknowledgements = [];
    await lane.settle(turns.splice(0), pending);
  };
  const exchange = async (request: FolderArchiveLoadRequestV1): Promise<FolderArchiveLoadReplyV1> => {
    let events: readonly ShardEventEnvelope[] = [...acknowledgements, {
      kind: "folder-archive-load", payload: { instance, request: encodeFolderArchiveLoadRequestV1(request) },
    }];
    for (;;) {
      const { observed, acknowledgements: pending } = await lane.turn(events, undefined);
      acknowledgements = pending;
      const replies: Uint8Array[] = [];
      const retained = turns.length;
      for (const turn of observed) {
        const effects = turn.effects.filter(effect => {
          const bytes = shellFolderArchiveReplyBytes(effect, instance);
          if (bytes === null) return true;
          replies.push(bytes);
          return false;
        });
        turns.push(effects.length === turn.effects.length ? turn : { ...turn, effects });
      }
      compactAcknowledgedTurns(turns, retained);
      if (replies.length > 0) {
        const reply = replies.length === 1 ? decodeFolderArchiveLoadReplyV1(request, replies[0]!) : null;
        if (reply === null) throw new Error("folder-archive.reply-authority");
        if (turns.length >= SETTLE_TURNS) await settle();
        return reply;
      }
      const last = observed.at(-1);
      if (!last || (acknowledgements.length === 0 && !last.deferredEvents && wireTurnStatusTag(last.status) !== "more-work"))
        throw new Error("folder-archive.reply-missing");
      events = acknowledgements;
      await yieldTurn();
    }
  };
  try {
    return await transferFolderArchiveV1(instance, lane.seq, source, signal, { exchange, yieldTurn }, progress);
  } finally {
    await settle();
  }
}
