/** 🛟️ Ways work could be lost on the way to another document: a given input not yet stored, a write claim taken by another tab, byte files held too late, and an unreadable last save overwritten. */
import { describe, expect, it } from "vitest";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { withBrowserCustodyV1 } from "../../../../../../../🏪️store/🌐️browser-store/🔒️custody/🟦️.ts";
import { withActiveBrowserCustodyV1 } from "../../../../../../../🏪️store/🌐️browser-store/🔒️custody/🧱️active/🟦️.ts";
import { storeHeldDocumentV1 } from "../../../📥️imported/🟦️.ts";
import { openBrowserDocumentV1 } from "../../../🚪️opening/🟦️.ts";
import { storeShownAgainV1, switchShownV1, replaceUnattachedV1, leaveDocumentV1, settlePreviousDocumentV1 } from "../../🟦️.ts";

const bytes = (text: string) => new TextEncoder().encode(text);
const locks = { request: async (name: string, _options: unknown, run: (lock: unknown) => Promise<unknown>) => run({ name, mode: "exclusive" }) } as unknown as Pick<LockManager, "request">;
const create = (store: Awaited<ReturnType<typeof createBrowserStoreV1>>) => withBrowserCustodyV1(locks, "a", async permit => { const { generation } = await store.reserveCustody("a", permit); await store.createReserved("a", "House", "s", undefined, generation, permit); });
const write = (store: Awaited<ReturnType<typeof createBrowserStoreV1>>, value: Uint8Array, revision: number | null) => withActiveBrowserCustodyV1(store, locks, "a", ({ custody }) => store.write("a", value, revision, { custody }));
const born = { id: "a", name: "Flowers", schema: "s", createdAt: 1, changedAt: 1, deleted: false, origin: "flowers" };

async function leave(options: { claimed: boolean; pending: boolean }) {
  let text = "born", revision = 1, changes = 0;
  const done: string[] = [];
  const left = await leaveDocumentV1({
    quiesce: async () => { if (options.pending) { text = "edited"; changes = 1; } },
    archive: async () => bytes(text),
    claimed: () => options.claimed,
    store: async (present) => { done.push("stored"); if (new TextDecoder().decode(present) !== "born") revision = 2; },
    keepCopy: async (present) => void done.push(`copy ${new TextDecoder().decode(present)}`),
    entry: async () => born,
    revision: async () => revision,
    changes: async () => changes,
  });
  const settled = await settlePreviousDocumentV1(left.before, async () => void done.push("removed"));
  return { done, kept: settled.kept };
}

describe("leaving a document", () => {
  it("keeps an example whose last input had not run yet", async () => {
    expect(await leave({ claimed: true, pending: true })).toEqual({ done: ["stored"], kept: true });
  });

  it("still removes an untouched example", async () => {
    expect(await leave({ claimed: true, pending: false })).toEqual({ done: ["stored", "removed"], kept: false });
  });

  it("writes nothing over another tab's work once the claim is lost, and keeps a copy", async () => {
    expect(await leave({ claimed: false, pending: true })).toEqual({ done: ["copy edited"], kept: true });
  });

  it("holds the byte files of a copy before writing it", async () => {
    const done: string[] = [];
    await storeHeldDocumentV1({ create: async () => "copy", hold: async () => (done.push("held"), []), write: async () => (done.push("written"), { ok: true }), discard: async () => void done.push("discarded") });
    expect(done).toEqual(["held", "written"]);
  });

  it("never prunes the unreadable last save it opened an older one for", async () => {
    const records = memoryRecordStoreV1(), store = await createBrowserStoreV1(records, {});
    await create(store);
    await write(store, bytes("one"), null);
    await write(store, bytes("two"), 1);
    await records.transaction("write", async (transaction) => transaction.put("checkpoints", ["a", 2], { sha256: "0".repeat(64), savedAt: 0, bytes: bytes("torn") }));
    expect((await store.read("a"))?.recovered).toBe(true);
    for (let revision = 2; revision < 8; revision++) await write(store, bytes(`later ${revision}`), revision);
    expect(await records.transaction("read", async (transaction) => transaction.get("checkpoints", ["a", 2]))).toBeDefined();
  });

  it("says so when the drawing opened is an earlier save", async () => {
    let told = 0;
    await openBrowserDocumentV1({
      store: { read: async () => ({ bytes: bytes("one"), revision: 2, savedAt: 0, recovered: true }) },
      writeInitial: async () => ({ ok: true, revision: 3 }),
      start: async () => ({ load: async () => {}, archive: async () => bytes("one"), identity: async () => "d", attach: async () => true, publish: async () => true, discard: async () => {} }),
      recovered: () => { told += 1; },
    }, { id: "a", name: "House", schema: "s" }, new AbortController().signal);
    expect(told).toBe(1);
  });
});

describe("a switch and a write that are not done", () => {
  it("is refused while given input has not run", async () => {
    const touched: string[] = [];
    await expect(leaveDocumentV1({ quiesce: async () => false, archive: async () => (touched.push("read"), bytes("x")), claimed: () => true, store: async () => {}, keepCopy: async () => {}, entry: async () => born, revision: async () => 1, changes: async () => 0 })).rejects.toThrow("busy");
    expect(touched).toEqual([]);
  });

  it("opens a recovered drawing although the mark cannot be written", async () => {
    const records = memoryRecordStoreV1();
    let full = false;
    const store = await createBrowserStoreV1({ ...records, transaction: (mode, body) => (full && mode === "write" ? Promise.reject(new DOMException("full", "QuotaExceededError")) : records.transaction(mode, body)) }, {});
    await create(store);
    await write(store, bytes("one"), null);
    await write(store, bytes("two"), 1);
    await records.transaction("write", async (transaction) => transaction.put("checkpoints", ["a", 2], { sha256: "0".repeat(64), savedAt: 0, bytes: bytes("torn") }));
    full = true;
    expect((await store.read("a"))?.recovered).toBe(true);
  });
});

describe("a switch after an earlier one failed", () => {
  for (const [step, done] of [["keeping the shown state", ["told"]], ["loading", ["present"]], ["keeping the loaded one", ["present", "loaded", "told"]], ["nothing", ["present", "loaded", "kept"]]] as const) {
    it(`stores again, with ${step} failing`, async () => {
      const seen: string[] = [];
      const fail = (at: string) => { if (step === at) throw new Error(at); };
      await replaceUnattachedV1({
        keepPresent: async () => { fail("keeping the shown state"); seen.push("present"); },
        load: async () => { fail("loading"); seen.push("loaded"); return "applied"; },
        applied: () => true,
        keepLoaded: async () => { fail("keeping the loaded one"); seen.push("kept"); },
        tell: () => void seen.push("told"),
      }).catch(() => {});
      expect(seen).toEqual(done);
    });
  }
});

describe("a switch in which a step fails", () => {
  for (const step of ["close", "load", "keep"] as const) {
    it(`stores what is on screen at once when ${step} fails`, async () => {
      const seen: string[] = [];
      const at = (name: string) => { if (name === step) throw new Error(name); seen.push(name); };
      await expect(switchShownV1({ close: () => at("close"), load: async () => (at("load"), "applied"), applied: () => true, keep: async () => at("keep"), rebind: async () => at("rebind"), recover: async (loaded) => void seen.push(`recover ${loaded ? "shown" : "previous"}`) })).rejects.toThrow(step);
      expect(seen.at(-1)).toBe(`recover ${step === "keep" ? "shown" : "previous"}`);
    });
  }

  it("keeps it as an entry of its own when attaching the old one fails, and repeats with growing pauses until it works", async () => {
    const pauses: number[] = [], seen: string[] = [];
    let attempts = 0;
    await storeShownAgainV1({
      ways: [async () => { throw new Error("attach"); }, async () => { if (++attempts < 4) throw new Error("attach"); }],
      wait: async (milliseconds) => void pauses.push(milliseconds),
      alive: () => true,
      failing: () => void seen.push("not saved"),
      recovered: () => void seen.push("saved"),
    });
    for (let turn = 0; turn < 60; turn++) await Promise.resolve();
    expect([seen, pauses]).toEqual([["not saved", "saved"], [1000, 2000, 4000]]);
  });
});
