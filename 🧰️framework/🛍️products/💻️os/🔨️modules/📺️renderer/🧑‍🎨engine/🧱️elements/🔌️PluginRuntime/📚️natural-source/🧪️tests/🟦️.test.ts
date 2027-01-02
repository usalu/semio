import { Blob } from "node:buffer";
import { createHash } from "node:crypto";
import { setFlagsFromString } from "node:v8";
import { runInNewContext } from "node:vm";
import { describe, expect, it, vi } from "vitest";
import { yieldPluginUiContinuation } from "../../⏩️continuation-yield/🟦️.ts";
import cases from "../🧫️fixtures/🔣️.json";
import { NATURAL_SOURCE_PAGE_BYTES, NATURAL_SOURCE_PAGES_PER_TURN, NATURAL_SOURCE_READ_CHUNK_BYTES, streamNaturalSourceV1, type NaturalSourceCrossingV1, type NaturalSourceFileV1, type NaturalSourceIngressV1 } from "../🟦️.ts";

const declaration = { formatKind: "s.stdio.ifc@4", extension: ".ifc", mediaType: "application/x-ifc", binary: true };

/** 🎭️ A guest that takes up to `takes` staged pages in order, hashes them, discards the rest and answers cumulatively in the same turn, or on the next wake when `pending`. */
function fakeGuest(options: { readonly refuse?: boolean; readonly retryPage?: number; readonly takes?: number; readonly pending?: boolean; readonly onPage?: (index: number) => void } = {}) {
  const hash = createHash("sha256");
  const log: string[] = [];
  let pages = 0, bytes = 0, turns = 0, offered = 0, retried = false, owed: NaturalSourceIngressV1;
  let loan: unknown, extent = 0;
  const ack = (phase: string, result: string, pageIndex?: number): NaturalSourceIngressV1 => ({ tag: "natural-source-ack", val: { loan, owner: 7n, seq: 3n, kind: 241, extent, phase, pageIndex, result } });
  const cross = async ({ events, page }: NaturalSourceCrossingV1): Promise<NaturalSourceIngressV1> => {
    turns += 1;
    if (page) {
      expect(events).toEqual([]);
      const staged = [page, ...page.following!];
      expect(staged.length).toBeLessThanOrEqual(Math.min(NATURAL_SOURCE_PAGES_PER_TURN, Math.ceil(extent / NATURAL_SOURCE_PAGE_BYTES) - pages));
      offered += staged.length;
      if (page.cursor.pageIndex === options.retryPage && !retried) {
        retried = true;
        return { tag: "backpressure", val: page.cursor };
      }
      for (const [at, { cursor, bytes: content }] of staged.slice(0, options.takes).entries()) {
        expect(cursor).toMatchObject({ owner: 7n, seq: 3n, instance: 7, kind: 241, generation: 2n, itemCount: 1, metadata: extent, pageCount: Math.ceil(extent / NATURAL_SOURCE_PAGE_BYTES), pageIndex: page.cursor.pageIndex + at });
        expect(cursor.pageIndex).toBe(pages);
        expect(content.byteLength).toBe(Math.min(NATURAL_SOURCE_PAGE_BYTES, extent - bytes));
        hash.update(content);
        pages += 1;
        bytes += content.byteLength;
        options.onPage?.(cursor.pageIndex);
      }
      owed = ack("page", "accepted", pages - 1);
      return options.pending ? ack("page", "pending", pages - 1) : owed;
    }
    const [event] = events;
    if (event!.kind === "wake") return owed;
    const payload = event!.payload as { extent: number; control?: string };
    if (event!.kind === "natural-source-prepare") {
      extent = payload.extent;
      log.push("prepare");
      if (options.refuse) return ack("prepare", "refused");
      loan = { operationId: "0000000000000001", generation: "0000000000000002", instanceId: 7, declaration, extent };
      return ack("prepare", "accepted");
    }
    log.push(payload.control!);
    owed = ack(payload.control!, "accepted");
    return payload.control === "complete" ? ack("complete", "pending") : owed;
  };
  return { cross, log, digest: () => hash.digest("hex"), received: () => ({ pages, bytes }), turns: () => turns, offered: () => offered };
}

const run = (file: NaturalSourceFileV1, guest: ReturnType<typeof fakeGuest>, signal = new AbortController().signal, progress: (completed: number, total: number | null) => void = () => {}, yieldTurn: () => Promise<void> = async () => {}) =>
  streamNaturalSourceV1({ instanceId: 7, seq: 3n, declaration, file, signal, progress }, { cross: guest.cross, yieldTurn, now: () => 0 });

/** 🧪️ A file of `size` bytes made on demand, so only the slice being read exists. */
function syntheticFile(size: number, onSlice: (length: number, contents: ArrayBuffer) => void): NaturalSourceFileV1 {
  return {
    size,
    slice: (start = 0, end = size) => ({
      arrayBuffer: async () => {
        const chunk = new Uint8Array(end - start);
        onSlice(chunk.length, chunk.buffer);
        for (let at = 0; at < chunk.length; at += 512) chunk[at] = (start + at) / 512;
        return chunk.buffer;
      },
    }) as Blob,
  };
}

describe("natural source transfer", () => {
  it.each(cases.prepareLoan)("settles preparation with $name", async ({ steps, completion }) => {
    const controller = new AbortController();
    const extent = 1;
    const generation = "0000000000000002";
    const loan = { operationId: "0000000000000001", generation, instanceId: 7 };
    let next = 0;
    const transfer = streamNaturalSourceV1({
      instanceId: 7, seq: 3n, declaration, file: new Blob(["x"]), signal: controller.signal, progress: () => {},
    }, {
      now: () => 0,
      yieldTurn: async () => {},
      cross: async ({ events, page }) => {
        const step = steps[next++];
        const event = events[0];
        const control = (event?.payload as { control?: string } | undefined)?.control;
        const offered = page ? "page" : event?.kind === "natural-source-prepare" ? "prepare" : control ?? event?.kind;
        expect(offered).toBe(step?.event);
        if (!step) throw new Error("Unexpected source turn");
        if (step.result === "broken") throw new Error("Transport closed before receipt");
        if (step.abort) controller.abort();
        if (step.result === "idle") return undefined;
        return { tag: "natural-source-ack", val: {
          owner: 7n, seq: 3n, extent, kind: 241, loan: step.result === "retry" ? undefined : loan,
          result: step.result, phase: offered === "wake" ? "prepare" : offered, pageIndex: page?.cursor.pageIndex,
        } };
      },
    });
    if (completion === "cancelled") await expect(transfer).rejects.toMatchObject({ name: "AbortError" });
    else if (completion === "unconfirmed") await expect(transfer).rejects.toMatchObject({ reason: "unconfirmed-retirement" });
    else await expect(transfer).resolves.toBe("completed");
    expect(next).toBe(steps.length);
  });

  it.each(cases.text)("carries a $name unchanged", async ({ lead, character, trail }) => {
    const text = "a".repeat(lead) + character + "z".repeat(trail);
    const guest = fakeGuest();
    expect(await run(new Blob([text]), guest)).toBe("completed");
    expect(guest.log).toEqual(["prepare", "begin", "complete"]);
    expect(guest.digest()).toBe(createHash("sha256").update(text, "utf8").digest("hex"));
    expect(cases.pageBytes).toBe(NATURAL_SOURCE_PAGE_BYTES);
    expect(cases.readChunkBytes).toBe(NATURAL_SOURCE_READ_CHUNK_BYTES);
  });

  it.each(cases.invalidPageReceipts)("cancels the owned transfer after $name", async ({ pageIndex, result }) => {
    const guest = fakeGuest();
    const progress = vi.fn();
    const transfer = streamNaturalSourceV1({
      instanceId: 7, seq: 3n, declaration, file: new Blob(["x"]), signal: new AbortController().signal, progress,
    }, {
      now: () => 0,
      yieldTurn: async () => {
        if (guest.turns() > 5) throw Error("the malformed receipt left the transfer running");
      },
      cross: async crossing => {
        const response = await guest.cross(crossing);
        if (!crossing.page) return response;
        return { tag: response!.tag, val: { ...response!.val as object, pageIndex: Number(pageIndex), result } };
      },
    });
    await expect(transfer).rejects.toMatchObject({ reason: "foreign-ack" });
    expect(guest.log).toEqual(["prepare", "begin", "cancel"]);
    expect(progress.mock.calls).toEqual([[0, 1]]);
  });

  it("offers a refused page again", async () => {
    const guest = fakeGuest({ retryPage: 0 });
    expect(await run(new Blob(["x".repeat(200_000)]), guest)).toBe("completed");
    expect(guest.received()).toEqual({ pages: 4, bytes: 200_000 });
  });

  it("resends what the guest discarded, so a partly taken window arrives in order and unchanged", async () => {
    const text = Array.from({ length: 300_000 }, (_, at) => `${at};`).join("");
    const guest = fakeGuest({ takes: 5, pending: true });
    expect(await run(new Blob([text]), guest)).toBe("completed");
    expect(guest.digest()).toBe(createHash("sha256").update(text).digest("hex"));
  });

  it.each(["accepted", "refused"] as const)("hands the guest's notice on the completion receipt to the caller when %s", async (result) => {
    const guest = fakeGuest();
    const packed = new Uint8Array([1, 2, 3]);
    const heard: Uint8Array[] = [];
    const cross = async (crossing: NaturalSourceCrossingV1): Promise<NaturalSourceIngressV1> => {
      const answer = await guest.cross(crossing);
      const ack = answer?.val as { phase: string; result: string } | undefined;
      return ack?.phase === "complete" && ack.result === "accepted" ? { tag: answer!.tag, val: { ...ack, result, notice: packed } } : answer;
    };
    const transfer = streamNaturalSourceV1({ instanceId: 7, seq: 3n, declaration, file: new Blob(["x"]), signal: new AbortController().signal, progress: () => {}, notice: (bytes) => heard.push(bytes) }, { cross, yieldTurn: async () => {}, now: () => 0 });
    if (result === "accepted") expect(await transfer).toBe("completed");
    else await expect(transfer).rejects.toMatchObject({ reason: "refused", fault: packed });
    expect(heard).toEqual(result === "accepted" ? [packed] : []);
  });

  it("answers unsupported without reading when the guest refuses to prepare", async () => {
    const read = vi.fn();
    const guest = fakeGuest({ refuse: true });
    expect(await run(syntheticFile(1 << 24, read), guest)).toBe("unsupported");
    expect(read).not.toHaveBeenCalled();
    expect(guest.log).toEqual(["prepare"]);
  });

  it.each(cases.roundTrips)("moves 100 MB in $turns turns with $name", async ({ bytes, takes, pending, pages, turns, offered }) => {
    const guest = fakeGuest({ takes, pending });
    expect(await run(syntheticFile(bytes, () => {}), guest)).toBe("completed");
    expect(guest.received()).toEqual({ pages, bytes });
    expect(guest.turns()).toBe(turns);
    expect(guest.offered()).toBe(offered);
  }, 300_000);

  it("streams 200 MB with one chunk in memory and flat memory", async () => {
    const bun = (globalThis as { Bun?: { gc: (force: boolean) => void } }).Bun;
    if (!bun) setFlagsFromString("--expose-gc");
    const collect = bun ? () => bun.gc(true) : (runInNewContext("gc") as () => void);
    const size = 200 * 1024 * 1024;
    let largestRead = 0;
    let chunks: WeakRef<ArrayBuffer>[] = [];
    const retained: number[] = [];
    const guest = fakeGuest();
    let sampled = 0;
    const yieldAndSample = async () => {
      await yieldPluginUiContinuation();
      const pages = guest.received().pages;
      if (Math.floor(pages / 400) <= sampled) return;
      sampled = Math.floor(pages / 400);
      await new Promise(resolve => setTimeout(resolve, 0));
      collect();
      chunks = chunks.filter((chunk) => chunk.deref() !== undefined);
      retained.push(chunks.length);
    };
    const reports: [number, number | null][] = [];
    const source = syntheticFile(size, (length, contents) => {
      largestRead = Math.max(largestRead, length);
      chunks.push(new WeakRef(contents));
    });
    expect(await run(source, guest, undefined, (done, total) => reports.push([done, total]), yieldAndSample)).toBe("completed");
    expect(guest.received()).toEqual({ pages: 3200, bytes: size });
    expect(largestRead).toBe(NATURAL_SOURCE_READ_CHUNK_BYTES);
    expect(retained).toHaveLength(8);
    expect(Math.max(...retained)).toBeLessThanOrEqual(2);
    expect(reports.length).toBe(200 + 2);
    expect(reports.slice(-2)).toEqual([[size, size], [0, null]]);
  }, 300_000);

  it("cancels in the middle: the guest's loan is cancelled and no further byte is read", async () => {
    const abort = new AbortController();
    let reads = 0;
    const guest = fakeGuest({ onPage: (index) => index === 100 && abort.abort() });
    await expect(run(syntheticFile(1 << 23, () => (reads += 1)), guest, abort.signal)).rejects.toMatchObject({ name: "AbortError" });
    expect(guest.log).toEqual(["prepare", "begin", "cancel"]);
    expect(reads).toBe(7);
    expect(guest.received().pages).toBe(112);
  });


  it.each(cases.cancelCompletion)("settles a cancel with $name", async ({ field, value, completed }) => {
    const guest = fakeGuest();
    const abort = new AbortController();
    const reason = new DOMException("Selection cancelled", "AbortError");
    const packed = Uint8Array.of(3, 5, 7);
    const notice = vi.fn();
    const cross = async (crossing: NaturalSourceCrossingV1): Promise<NaturalSourceIngressV1> => {
      const answer = await guest.cross(crossing);
      const ack = answer?.val as { phase: string; loan: Readonly<Record<string, unknown>> } | undefined;
      if (ack?.phase === "complete") abort.abort(reason);
      if (ack?.phase !== "cancel") return answer;
      const reply = { ...ack, phase: "complete", notice: packed };
      if (field.startsWith("loan.")) return { ...answer, val: { ...reply, loan: { ...ack.loan, [field.slice(5)]: value } } };
      return { ...answer, val: field === "" ? reply : { ...reply, [field]: field === "owner" || field === "seq" ? BigInt(value) : value } };
    };
    const transfer = streamNaturalSourceV1({
      instanceId: 7, seq: 3n, declaration, action: { id: "importFile", args: new Uint8Array() },
      file: new Blob(["x"]), signal: abort.signal, progress: () => {}, notice,
    }, { cross, yieldTurn: async () => {}, now: () => 0 });
    if (completed) {
      expect(await transfer).toBe("completed");
      expect(notice).toHaveBeenCalledExactlyOnceWith(packed);
    } else {
      await expect(transfer).rejects.toMatchObject({
        reason: "unconfirmed-retirement",
        cause: { errors: [reason, expect.objectContaining({ reason: "foreign-ack" })] },
      });
      expect(notice).not.toHaveBeenCalled();
    }
    expect(guest.log).toEqual(["prepare", "begin", "complete", "cancel"]);
  });

  it("aborts cleanly when the file can no longer be read", async () => {
    const guest = fakeGuest();
    const file = { size: 8192, slice: () => ({ arrayBuffer: async () => Promise.reject(new DOMException("gone", "NotReadableError")) }) as Blob };
    await expect(run(file, guest)).rejects.toMatchObject({ reason: "file-changed" });
    expect(guest.log).toEqual(["prepare", "begin", "cancel"]);
  });
});
