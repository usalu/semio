import { expect, test } from "bun:test";
import { KernelOriginalOperationIssuer, KernelOriginalResourcePool, OriginalJobFunds, OriginalOperationSource, OriginalSelfIssuedTurns, originalSourceJob, type OriginalGuestExports, type OriginalOperationReceipt } from "../../🟦️.ts";

/** 🧪️ Laws of job funding: output paging (pending is a retry, held output resumes), cancellation, progress, the Kernel-issued source, and the self-issued child. Native reference: `🔌️plugin/🖥️host/🎭️guest-runtime/💼️job-crossing/🦀️.rs` (`JobFunds`). */
const zero = { copiedItems: 0n, copiedBytes: 0n, retainedCapacityBytes: 0n, releasedBytes: 0n };
const none = { tag: "none" };
const some = (val: unknown) => ({ tag: "some", val });
const reply = (budget: { input: unknown }, spent = zero, extra: object = {}) => ({ input: budget.input, spent, workUnitsSpent: 1n, refusal: none, ...extra });

function guest(pages: (Uint8Array | undefined)[], closeAfter = pages.length, start = 0) {
  const log: string[] = [];
  let read = 0;
  let offset = start;
  const total = start + pages.reduce((sum, page) => sum + (page?.length ?? 0), 0);
  const jobs = {
    startJob: async (_source: unknown, budget: { input: unknown }) => (log.push("start"), reply(budget, zero, { admitted: true })),
    stepJob: async (_job: bigint, budget: { input: unknown }) => (log.push("step"), reply(budget, zero, { outcome: some({ state: "done", byteLength: BigInt(total) }) })),
    readJobOutput: async (_job: bigint, budget: { input: unknown }) => {
      log.push("read");
      const index = read++;
      const page = pages[index];
      if (index >= closeAfter) return reply(budget, zero, { chunk: some({ offset: BigInt(offset), bytes: none, outputClosed: true }) });
      const chunk = { offset: BigInt(offset), bytes: page === undefined ? none : some(page), outputClosed: index === pages.length - 1 };
      offset += page?.length ?? 0;
      return reply(budget, { ...zero, copiedBytes: BigInt(page?.length ?? 0), copiedItems: 1n }, { chunk: some(chunk) });
    },
    acknowledgeJobOutput: async (_job: bigint, budget: { input: unknown }) => (log.push("ack"), reply(budget, zero, { acknowledged: true })),
    cancelJob: async (_job: bigint, budget: { input: unknown }) => (log.push("cancel"), reply(budget, zero, { admitted: true })),
  };
  return { jobs: jobs as never, log };
}

const clock = (start = 0n, stride = 1n) => { let now = start; return () => { const at = now; now += stride; return at; }; };

test("a pending page is retried until the output closes, not a fatal stall", async () => {
  const { jobs, log } = guest([new Uint8Array([1, 2]), undefined, undefined, new Uint8Array([3])]);
  const funds = new OriginalJobFunds(1n, 0n, 1_000_000n, clock());
  expect(await funds.step(jobs, 9n)).toEqual({ status: "done", value: new Uint8Array([1, 2, 3]) });
  expect(log.filter((entry) => entry === "read").length).toBe(4);
});

test("an output that never offers a page stalls once the pending bound is spent", async () => {
  const { jobs } = guest(Array.from({ length: 5000 }, () => undefined));
  await expect(new OriginalJobFunds(1n, 0n, 1_000_000_000n, clock()).step(jobs, 9n)).rejects.toThrow("original-job.output-stalled");
});

test("a pending page past the collection wall stalls without waiting for the bound", async () => {
  const { jobs, log } = guest(Array.from({ length: 5000 }, () => undefined));
  await expect(new OriginalJobFunds(1n, 0n, 3n, clock(1n, 20_000_000n)).step(jobs, 9n)).rejects.toThrow("original-job.output-stalled");
  expect(log.filter((entry) => entry === "read").length).toBeLessThan(10);
});

test("a step that spent its whole wall still drains its output on a wall of its own", async () => {
  const { jobs } = guest([new Uint8Array([1, 2]), undefined, undefined, new Uint8Array([3])]);
  expect(await new OriginalJobFunds(1n, 0n, 3n, clock(1n)).step(jobs, 9n)).toEqual({ status: "done", value: new Uint8Array([1, 2, 3]) });
});

test("an aborted collection keeps the held pages so the retried step resumes at the guest's offset", async () => {
  const { jobs } = guest([new Uint8Array([1]), new Uint8Array([2]), new Uint8Array([3])]);
  const held = new Map();
  const controller = new AbortController();
  const seen: bigint[] = [];
  await expect(new OriginalJobFunds(1n, 0n, 1_000_000n, clock()).step(jobs, 9n, { held, signal: controller.signal, onProgress: ({ bytes }) => { seen.push(bytes); if (bytes === 2n) controller.abort(); } })).rejects.toThrow("original-job.aborted");
  expect(held.get(9n)!.length).toBe(2n);
  expect(seen).toEqual([1n, 2n]);
  const resumed = guest([new Uint8Array([3])], 1, 2);
  const final = await new OriginalJobFunds(1n, 0n, 1_000_000n, clock()).step(resumed.jobs, 9n, { held });
  expect(final).toEqual({ status: "done", value: new Uint8Array([1, 2, 3]) });
  expect(held.has(9n)).toBe(false);
});

test("cancel drops the held output of its job", async () => {
  const { jobs, log } = guest([new Uint8Array([1])]);
  const held = new Map([[4n, { parts: [new Uint8Array([1])], length: 1n }]]);
  await new OriginalJobFunds(1n, 0n, 1_000_000n, clock()).cancel(jobs, 4n, { held });
  expect(held.size).toBe(0);
  expect(log).toEqual(["cancel"]);
});

test("a cancel the guest cannot fund yet is retried until it is admitted", async () => {
  const { jobs, log } = guest([]);
  const refusing = { ...(jobs as object), cancelJob: async (_job: bigint, budget: { input: unknown }) => (log.push("cancel"), reply(budget, zero, { admitted: log.length === 3 })) } as never;
  const held = new Map([[4n, { parts: [new Uint8Array([1])], length: 1n }]]);
  await new OriginalJobFunds(1n, 0n, 1_000_000n, clock()).cancel(refusing, 4n, { held });
  expect(log).toEqual(["cancel", "cancel", "cancel"]);
  expect(held.size).toBe(0);
});

test("a cancel the guest never admits stalls with its held output kept", async () => {
  const { jobs } = guest([]);
  const refusing = { ...(jobs as object), cancelJob: async (_job: bigint, budget: { input: unknown }) => reply(budget, zero, { admitted: false }) } as never;
  const held = new Map([[4n, { parts: [new Uint8Array([1])], length: 1n }]]);
  await expect(new OriginalJobFunds(1n, 0n, 3n, clock(1n)).cancel(refusing, 4n, { held })).rejects.toThrow("original-job.cancel-stalled");
  expect(held.size).toBe(1);
});

function strictGuest(bodies: Map<bigint, Uint8Array>, failAck: { count: number } = { count: 0 }) {
  let identity: bigint | undefined, offset = 0, ack = false;
  const log: string[] = [];
  const jobs = {
    stepJob: async (job: bigint, budget: { input: unknown }) => {
      log.push(`step${job}`);
      if ((identity !== undefined && identity !== job) || ack) throw new Error("InvariantViolated: actor job output differs from its retained request or closing phase");
      identity = job;
      return reply(budget, zero, { outcome: some({ state: "done", byteLength: BigInt(bodies.get(job)!.length) }) });
    },
    readJobOutput: async (job: bigint, budget: { input: unknown }) => {
      log.push(`read${job}`);
      const body = bodies.get(job)!;
      if (offset >= body.length) { ack = true; return reply(budget, zero, { chunk: some({ offset: BigInt(offset), bytes: none, outputClosed: true }) }); }
      const page = body.slice(offset, offset + 1);
      const at = offset;
      offset += 1;
      return reply(budget, zero, { chunk: some({ offset: BigInt(at), bytes: some(page), outputClosed: false }) });
    },
    acknowledgeJobOutput: async (job: bigint, budget: { input: unknown }) => {
      log.push(`ack${job}`);
      if (failAck.count > 0) { failAck.count--; return reply(budget, zero, { acknowledged: false }); }
      ack = false; identity = undefined; offset = 0;
      return reply(budget, zero, { acknowledged: true });
    },
    cancelJob: async (job: bigint, budget: { input: unknown }) => (log.push(`cancel${job}`), reply(budget, zero, { admitted: true })),
  };
  return { jobs: jobs as never, log };
}

test("a retried step acknowledges a closed output without stepping again", async () => {
  const failAck = { count: 5000 };
  const { jobs, log } = strictGuest(new Map([[1n, new Uint8Array([1, 2])]]), failAck);
  const held = new Map();
  await expect(new OriginalJobFunds(1n, 0n, 1_000_000_000n, clock()).step(jobs, 1n, { held })).rejects.toThrow("original-job.output-ack-stalled");
  failAck.count = 0;
  const final = await new OriginalJobFunds(1n, 0n, 1_000_000n, clock()).step(jobs, 1n, { held });
  expect(final).toEqual({ status: "done", value: new Uint8Array([1, 2]) });
  expect(log.filter((entry) => entry === "step1")).toHaveLength(1);
  expect(held.size).toBe(0);
});

test("cancel drains the unfinished output of its job before the next job steps", async () => {
  const failAck = { count: 5000 };
  const { jobs, log } = strictGuest(new Map([[1n, new Uint8Array([1, 2])], [2n, new Uint8Array([7])]]), failAck);
  const held = new Map();
  await expect(new OriginalJobFunds(1n, 0n, 1_000_000_000n, clock()).step(jobs, 1n, { held })).rejects.toThrow("original-job.output-ack-stalled");
  failAck.count = 0;
  await new OriginalJobFunds(1n, 0n, 1_000_000n, clock()).cancel(jobs, 1n, { held });
  expect(held.size).toBe(0);
  expect(await new OriginalJobFunds(1n, 0n, 1_000_000n, clock()).step(jobs, 2n, { held })).toEqual({ status: "done", value: new Uint8Array([7]) });
  expect(log.filter((entry) => entry === "step1")).toHaveLength(1);
});

function kernelSource() {
  const pool = new KernelOriginalResourcePool({ grant: { maximumItems: 100, maximumCopyBytes: 1000, maximumCapacityBytes: 1000, maximumReleaseBytes: 1000, maximumDepth: 8 }, fuel: 1000, maximumElapsedUs: 1_000_000n });
  const admission = new KernelOriginalOperationIssuer((request) => pool.admit(request)).admit({ grant: { maximumItems: 100, maximumCopyBytes: 1000, maximumCapacityBytes: 1000, maximumReleaseBytes: 1000, maximumDepth: 8 }, fuel: 1000, maximumElapsedUs: 1_000_000n });
  return new OriginalOperationSource(admission, clock(10n));
}

test("a short job slice preserves the Kernel-issued clock authority", () => {
  const source = kernelSource();
  const turn = source.issue();
  const started = source.operationClockUs();
  const funds = new OriginalJobFunds(source.operation, started, 1_000n, () => source.operationClockUs(), turn);
  expect(funds.crossing().input.work.absoluteDeadlineUs).toBe(turn.deadlineUs);
  expect(funds.crossing().deadlineUs).toBe(started + 1_000n);
  expect(funds.outputCrossing().input.work.absoluteDeadlineUs).toBe(turn.deadlineUs);
});

test("a Kernel-issued job request spends the actor's source and reports each guest receipt", async () => {
  const source = kernelSource();
  const receipts: OriginalOperationReceipt[] = [];
  const { jobs } = guest([new Uint8Array([1, 2, 3])]);
  const value = await originalSourceJob(source, (receipt) => receipts.push(receipt), 1_000n, (funds) => funds.step(jobs, 5n));
  expect(value).toEqual({ status: "done", value: new Uint8Array([1, 2, 3]) });
  expect(receipts.map((receipt) => receipt.input.epoch)).toEqual([1n, 2n, 3n]);
  expect(receipts.map((receipt) => receipt.spent.copiedBytes)).toEqual([0, 3, 0]);
  expect(source.retainedRemaining.maximumCopyBytes).toBe(997);
  expect(source.fuelRemaining).toBe(997);
  expect(source.outstanding).toBe(false);
});

test("a failing Kernel-issued request still reports its spend and throws its own failure", async () => {
  const source = kernelSource();
  const receipts: OriginalOperationReceipt[] = [];
  const { jobs } = guest([new Uint8Array([1])]);
  await expect(originalSourceJob(source, (receipt) => receipts.push(receipt), 1_000n, async (funds) => { await funds.step(jobs, 5n); throw new Error("first"); })).rejects.toThrow("first");
  expect(receipts).toHaveLength(3);
  expect(source.outstanding).toBe(false);
});

test("pending start, output read and acknowledgement receive fresh original epochs", async () => {
  const source = kernelSource();
  const receipts: OriginalOperationReceipt[] = [];
  const wires: Uint8Array[] = [];
  const reactor = {
    admitActorInput: async (wire: Uint8Array, budget: { input: unknown }) => {
      wires.push(wire);
      return reply(budget, zero, { ready: true, disposition: "retained" });
    },
  };
  let starts = 0, reads = 0, acknowledgements = 0;
  const jobs = {
    startJob: async (_job: bigint, budget: { input: unknown }) => reply(budget, zero, { admitted: ++starts === 2 }),
    stepJob: async (_job: bigint, budget: { input: unknown }) => reply(budget, zero, { outcome: some({ state:"done", byteLength:2n }) }),
    readJobOutput: async (_job: bigint, budget: { input: unknown }) => ++reads === 1
      ? reply(budget, { ...zero, copiedBytes:2n }, { chunk: some({ offset:0n, bytes:some(Uint8Array.of(3, 7)), outputClosed:false }) })
      : reply(budget, { ...zero, releasedBytes:2n }, { chunk: some({ offset:2n, bytes:none, outputClosed:true }) }),
    acknowledgeJobOutput: async (_job: bigint, budget: { input: unknown }) =>
      reply(budget, { ...zero, releasedBytes: ++acknowledgements === 1 ? 1n : 0n }, { acknowledged: acknowledgements === 2 }),
  };
  const report = (receipt: OriginalOperationReceipt) => receipts.push(receipt);
  await originalSourceJob(source, report, 1_000n, (funds) => funds.start({ reactor, jobs } as never, 9n, "kind", Uint8Array.of(21)));
  const result = await originalSourceJob(source, report, 1_000n, (funds) => funds.step(jobs as never, 9n));
  expect(result).toEqual({ status:"done", value:Uint8Array.of(3,7) });
  expect(wires).toHaveLength(2);
  expect(wires[0]!.length).toBeGreaterThan(wires[1]!.length);
  expect(receipts.map((receipt) => receipt.input.epoch)).toEqual(Array.from({ length:9 }, (_, i) => BigInt(i+1)));
  expect(source.retainedRemaining.maximumCopyBytes).toBe(998);
  expect(source.retainedRemaining.maximumReleaseBytes).toBe(997);
});

test("a request larger than the source's remaining stock is refused and cannot spend beyond it", async () => {
  const source = kernelSource();
  const { jobs } = guest([new Uint8Array(2000)]);
  await expect(originalSourceJob(source, () => {}, 1_000n, (funds) => funds.step(jobs, 5n))).rejects.toThrow();
  expect(source.retainedRemaining.maximumCopyBytes).toBeLessThanOrEqual(1000);
});

function childGuest(poll: () => Promise<unknown>, copiedBytes = 0n) {
  const calls: string[] = [];
  const guest = {
    reactor: {
      admitActorContext: async (budget: { input: unknown }) => (calls.push("admit"), reply(budget, { ...zero, copiedItems: 1n }, { ready: true })),
      admitActorInput: async (_wire: Uint8Array, budget: { input: unknown }) => reply(budget, zero, { ready: true, disposition:"retained" }),
      poll: async (budget: { input: unknown }) => (calls.push("poll"), (await poll(), { retainedReceipt: reply(budget, { ...zero, copiedBytes }) })),
    },
    jobs: {},
  } as unknown as OriginalGuestExports;
  return { guest, calls };
}

const shape = { maxEffects: 1, maxPatchBytes: 1, maxFrames: 1 };

test("a poll that fails without a receipt rethrows its own failure and later polls name it as the cause", async () => {
  const { guest: child } = childGuest(async () => { throw new TypeError("lift-failed"); });
  const turns = new OriginalSelfIssuedTurns(child, clock(1n));
  await expect(turns.poll([], shape)).rejects.toThrow("lift-failed");
  const later = await turns.poll([], shape).then(() => undefined, (error: Error & { cause?: unknown }) => error);
  expect(later?.message).toBe("original-turn.source-not-ready");
  expect((later?.cause as Error).message).toBe("lift-failed");
});

test("an exhausted self-issued stock is a typed fault, not an endless more-work spin", async () => {
  const { guest: child, calls } = childGuest(async () => {}, 21n << 20n);
  const turns = new OriginalSelfIssuedTurns(child, clock(1n));
  for (let turn = 0; turn < 3; turn += 1) await turns.poll([], shape);
  const fault = await turns.poll([], shape).then(() => undefined, (error: Error & { fault?: { code: string; params: { axis: string; remaining: string } } }) => error);
  expect(fault?.fault).toMatchObject({ code: "plugin.original-stock-exhausted", params: { axis: "maximumCopyBytes", remaining: String(1 << 20) } });
  expect(calls.filter((call) => call === "poll")).toHaveLength(3);
});

test("output of N bytes completes in ceil(N/page) crossings, each bounded by the schema page", async () => {
  const schema = (await import("../../💼️job/📄️output-page/🧬️schema/🔣️.json", { with: { type: "json" } })).default;
  const page = schema.properties.outputPageBytes.const;
  const total = page * 3 + 17;
  const body = Uint8Array.from({ length: total }, (_, index) => index % 251);
  let at = 0;
  const reads: bigint[] = [];
  const jobs = {
    stepJob: async (_job: bigint, budget: { input: unknown }) => reply(budget, zero, { outcome: some({ state: "done", byteLength: BigInt(total) }) }),
    readJobOutput: async (_job: bigint, budget: { input: unknown; retainedPolicy: { maximumCopyBytes: bigint } }) => {
      reads.push(budget.retainedPolicy.maximumCopyBytes);
      const count = Math.min(total - at, Number(budget.retainedPolicy.maximumCopyBytes));
      const chunk = { offset: BigInt(at), bytes: some(body.slice(at, at + count)), outputClosed: at + count === total };
      at += count;
      return reply(budget, { ...zero, copiedBytes: BigInt(count), copiedItems: 1n }, { chunk: some(chunk) });
    },
    acknowledgeJobOutput: async (_job: bigint, budget: { input: unknown }) => reply(budget, zero, { acknowledged: true }),
  };
  const result = await new OriginalJobFunds(1n, 0n, 1_000_000n, clock()).step(jobs as never, 9n);
  expect(result).toEqual({ status: "done", value: body });
  expect(reads.length).toBe(Math.ceil(total / page));
  expect(reads.every((copy) => copy <= BigInt(page))).toBe(true);
});
