/** 🧪 Crosses the real actor funds and renderer custody adapters with a controlled native guest. */
import { expect, test } from "bun:test";
import { OriginalOperationSource, originalSourceJob } from "./funds.ts";
import { drainTypedDownload, typedDownloadPortFromFundedCalls, TypedDownloadRetirementOwner } from "./drain.ts";

const origin = Object.freeze({ receiver: 7, operation: (1n << 63n) + 211n, generation: (1n << 59n) + 17n, sequence: 414, attempt: 9 });
const elapsed = 900_000n;
const clock = () => 11n;
const grant = { maximumItems: 40, maximumCopyBytes: 131072, maximumCapacityBytes: 8192, maximumReleaseBytes: 8192, maximumDepth: 8 };

test("early abort moves exact custody through the funded actor and retries the first poll", async () => {
  const operation = new OriginalOperationSource({ operation: 89n, generation: 3n, grant, fuel: 128, maximumElapsedUs: elapsed }, clock);
  const controller = new AbortController();
  const retirement = new TypedDownloadRetirementOwner();
  const events: string[] = [];
  const epochs: bigint[] = [];
  const record = (receipt: { input: { epoch: bigint } }) => epochs.push(receipt.input.epoch);
  let releases = 0, polls = 0;
  const jobs = {
    readTypedDownload: async (actual, budget) => {
      expect(actual).toEqual(origin);
      events.push("read");
      return { input: budget.input, spent: { copiedItems: 1n, copiedBytes: 23n, retainedCapacityBytes: 0n, releasedBytes: 0n },
        workUnitsSpent: 1n, outcome: { tag: "chunk", val: Uint8Array.of(7, 9) } };
    },
    retireTypedDownload: async (actual, budget) => {
      expect(actual).toEqual(origin);
      const accepted = ++releases === 2;
      events.push(accepted ? "accepted" : "pending");
      return { input: budget.input, spent: { copiedItems: accepted ? 1n : 0n, copiedBytes: 0n, retainedCapacityBytes: 0n, releasedBytes: 0n },
        workUnitsSpent: accepted ? 1n : 0n, outcome: accepted ? "accepted" : "pending" };
    },
  };
  const port = typedDownloadPortFromFundedCalls({
    read: async exact => {
      const result = await originalSourceJob(operation, record, elapsed, funds => funds.readTypedDownload(jobs, exact));
      return { ...result, refusal: result.refusal };
    },
    retire: async exact => {
      const result = await originalSourceJob(operation, record, elapsed, funds => funds.retireTypedDownload(jobs, exact), true);
      return { ...result, refusal: result.refusal };
    },
    drive: async () => {
      events.push("poll");
      if (++polls === 1) throw new Error("test first poll unavailable");
    },
  });
  const primary = new Error("cancelled after first chunk");
  await expect(drainTypedDownload("drawing.svg", "image/svg+xml", "identity", origin, port, retirement, {
    signal: controller.signal,
    sinkFactory: async () => ({
      write: async chunk => { expect(chunk).toEqual(Uint8Array.of(7, 9)); events.push("write"); controller.abort(primary); },
      close: async () => { events.push("close"); },
      abort: async reason => { expect(reason).toBe(primary); events.push("abort"); },
    }),
  })).rejects.toBe(primary);
  expect(retirement.size).toBe(1);
  await retirement.retry();
  expect(retirement.size).toBe(1);
  await retirement.retry();
  expect(retirement.size).toBe(0);
  expect(events).toEqual(["read", "write", "pending", "abort", "accepted", "poll", "poll"]);
  expect(epochs).toEqual([1n, 2n, 3n]);
  expect(operation.outstanding).toBe(false);
});
