import { expect, test } from "bun:test";
import cases from "../🧫️fixtures/poll-turn.json";
import { nextArchivePollTurnV1 } from "../🟦️.ts";

test("archive poll turns use the unthrottled timer fallback", async () => {
  const originalTimeout = globalThis.setTimeout;
  try {
    for (const row of cases) {
      const queued: { delay: number; run: () => void }[] = [];
      globalThis.setTimeout = ((run: () => void, delay: number) => { queued.push({ delay, run }); return 1; }) as typeof setTimeout;
      let resolved = false;
      const pending = nextArchivePollTurnV1(row.advanced).then(() => { resolved = true; });
      expect(resolved).toBe(false);
      expect(queued.map(({ delay }) => delay)).toEqual([row.delay]);
      queued[0]?.run();
      globalThis.setTimeout = originalTimeout;
      await pending;
      expect(resolved).toBe(true);
    }
  } finally {
    globalThis.setTimeout = originalTimeout;
  }
});
