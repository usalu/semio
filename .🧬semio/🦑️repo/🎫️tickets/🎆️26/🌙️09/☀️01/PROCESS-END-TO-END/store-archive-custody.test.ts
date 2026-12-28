import { test, expect } from "bun:test";
const root = process.cwd() + "/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/";
const { publishTrackedArchiveV1, receiveArchiveApplicationV1 } = await import(root + "📁️folder/📬️archive-receipt/🟦️.ts");
const { setWorkerPostTestSink } = await import(root + "🧾️document-state/🟦️.ts");
const { ActorMutationBarrierV1 } = await import(root + "🧷️actor-reservation/🛑️mutation-barrier/🟦️.ts");
for (const status of ["applied", "unavailable", "abort"] as const) test(`archive receipt ${status} holds until exact owner`, async () => {
  const barrier = new ActorMutationBarrierV1(10), abort = new AbortController(), events: any[] = [];
  const owner = { invalidateMutationPreparation: () => barrier.invalidate(), async trackLegacySend(work: () => Promise<void>, current: () => boolean) { const hold = barrier.admit(); if (!hold) throw Error("admit"); let success = false; try { await work(); success = current(); } finally { hold.finish(success); } } };
  const state: any = { config: { documentId: "doc", bindings: [] }, openClientInstanceId: "client", closed: false, docAbort: abort, browserActorReservation: owner };
  setWorkerPostTestSink((event: any) => events.push(event));
  try {
    publishTrackedArchiveV1(state, new Uint8Array([1, 2]));
    const id = events[0].archiveReceiptId; expect(Number.isSafeInteger(id)).toBe(true);
    const pause = barrier.pause(); expect(pause).not.toBeNull();
    expect(receiveArchiveApplicationV1(state, { clientInstanceId: "foreign", receiptId: id, status: "applied" })).toBe(false);
    expect(receiveArchiveApplicationV1(state, { clientInstanceId: "client", receiptId: id + 1, status: "applied" })).toBe(false);
    if (status === "abort") abort.abort(); else expect(receiveArchiveApplicationV1(state, { clientInstanceId: "client", receiptId: id, status })).toBe(true);
    expect(receiveArchiveApplicationV1(state, { clientInstanceId: "client", receiptId: id, status: "applied" })).toBe(false);
    expect(await pause.wait(new AbortController().signal)).toBe(status === "applied");
    pause.release(); barrier.close();
  } finally { abort.abort(); setWorkerPostTestSink(null); }
});
