/** 🧪 Exercises the actual host actor grants and debit receipt validator. */
import { expect, test } from "bun:test";
import { OriginalOperationSource, OriginalSelfIssuedTurns, originalSourceJob, originalOperationWorkerSource } from "./funds.ts";

const grant = { maximumItems: 40, maximumCopyBytes: 131072, maximumCapacityBytes: 8192, maximumReleaseBytes: 8192, maximumDepth: 8 };
const origin = Object.freeze({ receiver: 7, operation: (1n << 63n) + 211n, generation: (1n << 59n) + 17n, sequence: 414, attempt: 9 });
const elapsed = 900_000n;
const clock = () => 11n;
const spent = { copiedItems: 1n, copiedBytes: 23n, retainedCapacityBytes: 0n, releasedBytes: 0n };

function source() {
  return new OriginalOperationSource({ operation: 89n, generation: 3n, grant, fuel: 128, maximumElapsedUs: elapsed }, clock);
}

test("typed read and retire settle original actor receipts without narrowing the result token", async () => {
  const operation = source();
  const receipts = [];
  const jobs = {
    readTypedDownload: async (actual, budget) => {
      expect(actual).toEqual(origin);
      expect(budget.input.operation).toBe(89n);
      expect(budget.retainedPolicy.maximumCopyBytes).toBeLessThan(BigInt(grant.maximumCopyBytes));
      return { input: budget.input, spent, workUnitsSpent: 1n, outcome: { tag: "chunk", val: Uint8Array.of(7, 9) } };
    },
    retireTypedDownload: async (actual, budget) => {
      expect(actual).toEqual(origin);
      return { input: budget.input, spent, workUnitsSpent: 1n, outcome: "accepted" };
    },
  };
  const page = await originalSourceJob(operation, receipt => receipts.push(receipt), elapsed, funds => funds.readTypedDownload(jobs, origin));
  const closure = await originalSourceJob(operation, receipt => receipts.push(receipt), elapsed, funds => funds.retireTypedDownload(jobs, origin), true);
  expect(page.outcome).toEqual({ tag: "chunk", val: Uint8Array.of(7, 9) });
  expect(closure.outcome).toBe("accepted");
  expect(receipts.map(receipt => receipt.input.epoch)).toEqual([1n, 2n]);
  expect(receipts.map(receipt => [receipt.spent.copiedItems, receipt.spent.copiedBytes, receipt.workUnitsSpent])).toEqual([[1, 23, 1], [1, 23, 1]]);
  expect(operation.outstanding).toBe(false);
});

test("rejects foreign receipt before retirement outcome can escape", async () => {
  const operation = source();
  const receipts = [];
  const jobs = {
    retireTypedDownload: async (_, budget) => ({
      input: { ...budget.input, generation: budget.input.generation + 1n },
      spent, workUnitsSpent: 1n, outcome: "accepted",
    }),
  };
  await expect(originalSourceJob(operation, receipt => receipts.push(receipt), elapsed, funds => funds.retireTypedDownload(jobs, origin), true)).rejects.toThrow("original-job.foreign-receipt");
  expect(receipts).toHaveLength(0);
  expect(operation.nativeRefusal).toBeDefined();
});

test("rejects a typed read that spends beyond the narrowed output grant", async () => {
  const operation = source();
  const jobs = {
    readTypedDownload: async (_, budget) => ({
      input: budget.input, spent: { ...spent, copiedBytes: budget.retainedPolicy.maximumCopyBytes + 1n },
      workUnitsSpent: 1n, outcome: { tag: "complete" },
    }),
  };
  await expect(originalSourceJob(operation, () => {}, elapsed, funds => funds.readTypedDownload(jobs, origin))).rejects.toThrow("original-job.receipt-refused");
  expect(operation.nativeRefusal).toBeDefined();
});

test("signed actor host uses funded typed methods rather than raw jobs exports", async () => {
  const epochs: bigint[] = [];
  const reply = (budget, outcome) => {
    epochs.push(budget.input.epoch);
    return { input: budget.input, spent, workUnitsSpent: 1n, outcome };
  };
  const makeGuest = () => ({
    reactor: { admitActorContext: async budget => ({ ...reply(budget, null), ready: true }) },
    jobs: {
      readTypedDownload: async (actual, budget) => {
        expect(actual).toEqual(origin);
        return reply(budget, { tag: "complete" });
      },
      retireTypedDownload: async (actual, budget) => {
        expect(actual).toEqual(origin);
        return reply(budget, "accepted");
      },
    },
  });
  const emitted = new Function(originalOperationWorkerSource() + "\nreturn OriginalSelfIssuedTurns")();
  for (const Driver of [OriginalSelfIssuedTurns, emitted]) {
    const child = new Driver(makeGuest(), clock);
    expect((await child.readTypedDownload(origin)).outcome).toEqual({ tag: "complete" });
    expect((await child.retireTypedDownload(origin)).outcome).toBe("accepted");
  }
  expect(epochs).toEqual([1n, 2n, 3n, 1n, 2n, 3n]);
});
