/** 🧪️ Checks that crossing the mounted lane does not duplicate a deferred folder event or expose its receipts. */
import { expect, test } from "bun:test";
import native from "../../../../../../📡️spr/🧵️channel/📦️archive/🛬️ingress/🧪️tests/🧫️fixtures/📬️folder-load-wire/🔣️.json";
import type { ShardEventEnvelope } from "@semio-tech/framework/actor/shard-client/wire";
import type { WireTurnResult, WireVariant } from "../../🪝️wire-codec/🟦️.ts";
import { transferMountedFolderArchiveV1 } from "../🚪️mounted-turn/🟦️.ts";

const instance = native.replies[0].key.instance;
const unrelated = { tag: "clipboard-write", val: "other operation" };
const source = { document: "document-1", schema: "remodeling.scene", seal: { bytes: 6, sha256: new Uint8Array(32) },
  read: async (_offset: number, length: number) => new Uint8Array(length), current: async () => true };

function nativeReceipt(name: string, sequence = 1n): WireVariant {
  const row = native.replies.find(reply => reply.name === name)!;
  const bytes = Uint8Array.from(Buffer.from(row.wireHex, "hex"));
  const view = new DataView(bytes.buffer);
  view.setBigUint64(28, sequence, true);
  if (name === "received") view.setUint32(38, source.seal.bytes, true);
  return { tag: "send-message", val: { target: { tag: "shell", val: instance }, payload: bytes } };
}

function turn(effects: readonly WireVariant[] = [], deferredEvents = 0): WireTurnResult {
  return { effects, uiPatches: [], nextWake: null, status: { tag: "idle" }, deferredEvents };
}

test("a deferred event crosses once and the exact native reply stays within the owner", async () => {
  const replies = [turn([], 1), turn([nativeReceipt("admitted"), unrelated]), turn([nativeReceipt("received")]),
    turn([nativeReceipt("verified")]), turn([nativeReceipt("submitted")])];
  const offered: string[][] = [], settled: WireVariant[] = [];
  const lane = {
    seq: 1n,
    turn: async (events: readonly ShardEventEnvelope[]) => {
      offered.push(events.map(event => event.kind));
      return { observed: [replies.shift()!], acknowledgements: [] };
    },
    settle: async (turns: WireTurnResult[]) => { settled.push(...turns.flatMap(item => item.effects)); },
  };
  const operation = await transferMountedFolderArchiveV1(lane, instance, source, new AbortController().signal, async () => {});
  expect(operation).toBe(4611686018427387905n);
  expect(offered).toEqual([["folder-archive-load"], [], ["folder-archive-load"], ["folder-archive-load"], ["folder-archive-load"]]);
  expect(replies).toHaveLength(0);
  expect(settled).toEqual([unrelated]);
});

test("a receipt for another operation fails admission and preserves unrelated effects", async () => {
  const settled: WireVariant[] = [];
  const lane = {
    seq: 1n,
    turn: async () => ({ observed: [turn([nativeReceipt("admitted", 3n), unrelated])], acknowledgements: [] }),
    settle: async (turns: WireTurnResult[]) => { settled.push(...turns.flatMap(item => item.effects)); },
  };
  await expect(transferMountedFolderArchiveV1(lane, instance, source, new AbortController().signal, async () => {}))
    .rejects.toMatchObject({ custodyUnresolved: true, publishStarted: false });
  expect(settled).toEqual([unrelated]);
});
