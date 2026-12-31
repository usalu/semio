import { expect, test } from "bun:test";
import { startBrowserCustodyRecoveryV1 } from "../🔒️custody/🔄️sweep/🟦️.ts";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../🟦️.ts";
import fixture from "./custody-sweep.json";

for (const row of fixture) test(row.name, async () => {
  const limits: number[] = [];
  const delays: number[] = [];
  const scheduled = Promise.withResolvers<void>();
  const locks = {
    request: async <T>(_name: string, _options: LockOptions, run: LockGrantedCallback<T>) => await run(null),
  } as Pick<LockManager, "request">;
  const actual = await createBrowserStoreV1(memoryRecordStoreV1());
  const store: Parameters<typeof startBrowserCustodyRecoveryV1>[0] = {
    ...actual,
    async custodyRecoveryPage(_cursor: readonly string[] | undefined, limit: number) {
      limits.push(limit);
      return { next: null, items: row.blocked ? [{ id: "block5d", generation: 1, state: "pending" }] : [] };
    },
  };
  const sweep = startBrowserCustodyRecoveryV1(store, {
    async acknowledge() { throw Error("a blocked lock must prevent blob access"); },
  }, locks, {
    wait(milliseconds, signal) {
      if (milliseconds === 0) return Promise.resolve();
      delays.push(milliseconds);
      scheduled.resolve();
      return new Promise<void>(resolve => signal.addEventListener("abort", () => resolve(), { once: true }));
    },
  });
  await scheduled.promise;
  sweep.stop();
  await sweep.done;
  actual.close();
  expect(limits).toEqual([row.page]);
  expect(delays).toEqual([row.delay]);
});
