import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "../🧫️fixtures/poll-wakeup.json";
import { nextArchivePollTurnV1 } from "../🟦️.ts";

test("a newly aborted poll wakes once while an observed abort stays paced", async () => {
  const originalSet = globalThis.setTimeout, originalClear = globalThis.clearTimeout;
  const db = new Database(":memory:");
  try {
    for (const row of cases) {
      let now = 0, id = 0, settledAt: number | null = null;
      const timers = new Map<number, { at: number; run: () => void }>();
      globalThis.setTimeout = ((run: () => void, delay: number) => { const key = ++id; timers.set(key, { at: now + delay, run }); return key; }) as typeof setTimeout;
      globalThis.clearTimeout = ((key: number) => { timers.delete(key); }) as typeof clearTimeout;
      const controller = new AbortController();
      if (row.abortAt === 0) controller.abort();
      const pending = nextArchivePollTurnV1(false, controller.signal, row.observed).then(() => { settledAt = now; });
      await Promise.resolve();
      for (now = 1; now <= 32 && settledAt === null; now++) {
        if (row.abortAt === now) controller.abort();
        for (const [key, timer] of timers) if (timer.at <= now) { timers.delete(key); timer.run(); }
        await Promise.resolve();
      }
      const oracle = db.query("SELECT CASE WHEN ? = 1 OR ? IS NULL THEN 32 ELSE ? END AS at").get(row.observed ? 1 : 0, row.abortAt, row.abortAt) as { at: number };
      expect(settledAt).toBe(oracle.at);
      expect(settledAt).toBe(row.settledAt);
      expect(timers.size).toBe(0);
      await pending;
    }
  } finally {
    globalThis.setTimeout = originalSet;
    globalThis.clearTimeout = originalClear;
    db.close();
  }
});
