import { expect, test } from "bun:test";
import { ChannelLifecycle } from "../../🔌️channel-lifecycle/🟦️.ts";
import { DocumentPackCache } from "../../📦️document-pack-cache/🟦️.ts";
import type { AppFrameValue } from "../../../🪢️wire-contracts/🟦️.ts";
import { ArchiveTransfer } from "../🟦️.ts";
import vectors from "../🧫️fixtures/read-cancellation.json";

const parent = () => ({ parent_pack: new Uint8Array([5]), parent_spr: new Uint8Array([6, 7]), members: [] });
const frames = (archive = parent()): AppFrameValue[] => [{ DocumentArchive: { in_reply_to: 1, archive } }];

for (const vector of vectors) {
  test(`cancel archive read at ${vector.at}`, async () => {
    const controller = new AbortController();
    const reason = new Error(vector.at);
    const cache = new DocumentPackCache(new ChannelLifecycle());
    cache.remember(Uint8Array.of(1), Uint8Array.of(2));
    const reply = Promise.withResolvers<AppFrameValue[]>();
    let sends = 0;
    const transfer = new ArchiveTransfer({ nextSeq: () => 1, send: () => { sends += 1; return reply.promise; } } as never, cache, "test");
    const progress: { completed: number; total: number | null }[] = [];
    if (vector.at === "before") controller.abort(reason);
    const outcome = transfer.read(controller.signal, (completed, total) => {
      progress.push({ completed, total });
      if ((vector.at === "initial-progress" && total === null) || (vector.at === "final-progress" && total !== null)) controller.abort(reason);
    }).catch(error => error);
    if (vector.at === "pending") controller.abort(reason);
    reply.resolve(frames());
    if (vector.at === "reply-delivery") queueMicrotask(() => controller.abort(reason));
    expect(await outcome).toBe(reason);
    expect(sends).toBe(vector.sends);
    expect(progress).toEqual(vector.progress);
    expect(cache.documentPack()).toEqual({ pack: Uint8Array.of(1), spr: Uint8Array.of(2) });
  });
}

test("a successful read keeps guest bytes, caller bytes and the cache independent", async () => {
  const guest = parent();
  const expected = structuredClone(guest);
  const cache = new DocumentPackCache(new ChannelLifecycle());
  const transfer = new ArchiveTransfer({ nextSeq: () => 1, send: async () => frames(guest) } as never, cache, "test");
  const caller = await transfer.read();
  expect(caller).toEqual(expected);
  guest.parent_pack.fill(9);
  (caller.parent_spr as Uint8Array).fill(8);
  expect(cache.documentPack()).toEqual({ pack: expected.parent_pack, spr: expected.parent_spr });
});

test("a reply cannot repopulate the archive cache after its channel retires", async () => {
  const lifecycle = new ChannelLifecycle();
  const cache = new DocumentPackCache(lifecycle);
  const guest = parent();
  cache.remember(Uint8Array.of(1), Uint8Array.of(2));
  const transfer = new ArchiveTransfer({ nextSeq: () => 1, send: async () => frames(guest) } as never, cache, "test");
  const caller = await transfer.read(undefined, (_completed, total) => {
    if (total !== null) {
      lifecycle.retire();
      cache.forget();
    }
  });
  expect(caller).toEqual(structuredClone(guest));
  expect(cache.documentPack()).toBeNull();
});
