type TestSource = { readonly directory: string; readonly url: string };

/** 🛑 LAW: `ShardClient.cancelJob` sends a REQUEST (`{ kind: "cancelJob", requestId }`, `🟦️.ts`'s own
 * `OutboundMessage` union), so the generated worker owes it a `"result"` and at least one liveness
 * beat — exactly like `startJob`/`stepJob`/`turn`. A `cancelJob` the worker answers with nothing
 * leaves the request outstanding in `pending` forever while no beat is recorded, and the watchdog then
 * reports the one thing that never happened: `the worker was silent for N ms; outstanding: cancelJob
 * … A guest turn that never yields`.
 *
 * 🧊️ Ticket 26/09/02/PUZZLE-3D-END-TO-END wave B42, battery wasm #56: `engagement-abort` PASSed at
 * 720.9 s and pushed `Effect::CancelJob`; the very next outliner interaction waited 30 268 ms and
 * `shard 0` was terminated with `outstanding: cancelJob puzzle#1 started 18603 ms ago`, taking
 * `puzzle#1` and every later verdict with it. The guest's own `jobs::cancel-job` spends ZERO teardown
 * units (`engagement_abort_tears_the_fill_plan_down_across_turns_and_never_inside_one`, puzzle3d): the
 * shard died of an unanswered request, not of guest work.
 * @see 🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts */
export async function registerCancelJobReplyTests(
  vitest: NonNullable<ImportMeta["vitest"]>,
  dependencies: import("@semio-tech/framework-actor/shard-client").ShardClientTestDependenciesV1,
  _testSource: TestSource,
): Promise<void> {
  const { SHARD_LIVENESS_POLICY } = dependencies;
  const { describe, it, expect } = vitest;

  const workerContext = async (cancelJob: (job: bigint) => Promise<unknown>, extra: Record<string, unknown> = {}) => {
    const vm = await import("node:vm");
    const { shardWorkerSource } = await import("../../🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts");
    const { classicShardWorkerSource } = await import("../✂️worker-vm-source/🟦️.ts");
    const posted: Record<string, unknown>[] = [];
    let dispatch: ((event: { data: Record<string, unknown> }) => Promise<void>) | null = null;
    const context = vm.createContext({
      WebAssembly: { Suspending: class {}, promising: (value: unknown) => value },
      TextDecoder,
      console: { log: () => {}, error: () => {}, warn: () => {} },
      setInterval: () => null,
      clearInterval: () => {},
      setTimeout,
      self: { postMessage: (message: Record<string, unknown>) => posted.push(message), addEventListener: (kind: string, callback: typeof dispatch) => { if (kind === "message") dispatch = callback; } },
      api: { cancelJob, startJob: cancelJob, stepJob: cancelJob, ...extra },
    });
    new vm.Script(classicShardWorkerSource(shardWorkerSource())).runInContext(context);
    new vm.Script('actors.set("a", { api, activationGeneration: 1n, pendingAssets: [] });').runInContext(context);
    const send = dispatch as unknown as ((event: { data: Record<string, unknown> }) => Promise<void>) | null;
    if (!send) throw new Error("Missing generated worker dispatcher");
    return { posted, send, yieldTurn: () => new vm.Script("driveYield()").runInContext(context) as Promise<void>, replace: () => new vm.Script('actors.set("a", { api, activationGeneration: 2n, pendingAssets: [] });').runInContext(context) };
  };

  describe("ShardWorkerCancelJobReply", () => {
    it("answers a cancelJob request with a result and a beat, and hands the job on to the guest", async () => {
      const seen: bigint[] = [];
      const { posted, send } = await workerContext(async (job) => {
        seen.push(job);
        return { status: "done", value: new Uint8Array([4, 5]) };
      });
      await send({ data: { kind: "cancelJob", requestId: "c0", actorId: "a", activationGeneration: 1n, job: 5n } });
      const result = posted.find((message) => message.kind === "result" && message.requestId === "c0");
      expect(seen).toEqual([5n]);
      expect(result, "a cancelJob request the worker never answers is the outstanding request the watchdog kills the shard over").toBeTruthy();
      expect(result?.ok).toBe(true);
      expect(result?.value).toEqual({ status: "done", value: new Uint8Array([4, 5]) });
      expect(typeof (result as { beat?: { turnSeq?: number } })?.beat?.turnSeq, "an unanswered request is also an unbeaten one — the worker looks dead rather than busy, and since 2026-09-15 the beat RIDES the reply instead of costing its own message").toBe("number");
      expect(SHARD_LIVENESS_POLICY.missedLimit).toBeGreaterThan(0);
      console.log(`shard-worker.cancel-job-reply posts=${posted.map((message) => message.kind).join(",")}`);
    });

    it("still answers a cancelJob for an actor that is already gone, instead of stranding the request", async () => {
      const { posted, send } = await workerContext(async () => {
        throw new Error("a disposed actor must never be asked");
      });
      await send({ data: { kind: "cancelJob", requestId: "c1", actorId: "gone", activationGeneration: 1n, job: 9n } });
      const result = posted.find((message) => message.kind === "result" && message.requestId === "c1");
      expect(result, "a cancel for a disposed actor is a no-op the caller must still be told about").toBeTruthy();
      expect(result?.ok).toBe(true);
      expect(result?.value).toEqual({ status: "unavailable" });
    });

    it("rejects stale activation generations for every job operation", async () => {
      const { posted, send } = await workerContext(async () => { throw new Error("must not enter guest"); });
      for (const kind of ["startJob", "stepJob", "cancelJob"]) {
        await send({ data: { kind, requestId: kind, actorId: "a", activationGeneration: 2n, job: 9n } });
        const result = posted.find((message) => message.kind === "result" && message.requestId === kind);
        expect(result?.ok).toBe(false);
        expect(result?.error).toContain("activation-mismatch");
      }
    });

    it("rejects each queued job operation when its actor is replaced", async () => {
      let release!: () => void;
      const gate = new Promise<void>((resolve) => { release = resolve; });
      const { posted, send, replace } = await workerContext(async () => { await gate; return { status: "admitted" }; });
      const first = send({ data: { kind: "cancelJob", requestId: "holding", actorId: "a", activationGeneration: 1n, job: 9n } });
      await Promise.resolve();
      const queued = ["startJob", "stepJob", "cancelJob"].map((kind) => send({ data: { kind, requestId: kind, actorId: "a", activationGeneration: 1n, job: 9n } }));
      await Promise.resolve();
      replace();
      release();
      await Promise.all([first, ...queued]);
      for (const kind of ["startJob", "stepJob", "cancelJob"]) {
        const result = posted.find((message) => message.kind === "result" && message.requestId === kind);
        expect(result?.ok).toBe(false);
        expect(result?.error).toContain("activation-mismatch");
      }
    });

    it("validates neutral wake vectors with Ajv", async () => {
      const { readFile } = await import("node:fs/promises");
      const { default: Ajv } = await import("ajv");
      const base = new URL("../../../../../../🔨️modules/🎭️actor/📮️shard-client/📨️messages/🧬️wake-turn/", import.meta.url);
      const schema = JSON.parse(await readFile(new URL("🔣️.json", base), "utf8"));
      const vectors = JSON.parse(await readFile(new URL("📋️vectors.json", base), "utf8"));
      const valid = new Ajv().compile(schema);
      expect(vectors.every(valid)).toBe(true);
      expect(valid({ kind: "wakeTurn", actorId: "", activationGeneration: "0" })).toBe(false);
      expect(valid({ kind: "wakeTurn", actorId: "a", activationGeneration: "18446744073709551615" })).toBe(true);
      expect(valid({ kind: "wakeTurn", actorId: "a", activationGeneration: "18446744073709551616" })).toBe(false);
    });

    it("yields a real task without MessageChannel", async () => {
      const { yieldTurn } = await workerContext(async () => {});
      const order: string[] = [];
      setTimeout(() => order.push("timer"), 0);
      await yieldTurn();
      order.push("yielded");
      expect(order).toEqual(["timer", "yielded"]);
    });

    it("wakes only the current activation at a paid poll boundary", async () => {
      for (const [actorId, generation, carries] of [["a", 1n, false], ["a", 2n, false], ["other", 1n, false], ["a", 1n, true]] as const) {
        let release!: () => void;
        const gate = new Promise<void>((resolve) => { release = resolve; });
        let polls = 0;
        const first = { status: { tag: "more-work" }, uiPatches: [], effects: carries ? [{ tag: "completed", val: [3] }] : [], commandIngress: { tag: "idle" }, coldPairIngress: { tag: "idle" }, retainedReceipt: { epoch: 1n } };
        const carried = { ...first, status: { tag: "idle" }, effects: [{ tag: "completed", val: [7] }], retainedReceipt: { epoch: 2n } };
        const { posted, send } = await workerContext(async () => {}, { originalSource: { deadlineUs: 10000000n, fuelRemaining: 1000, operationClockUs: () => 0n }, poll: async () => { polls++; if (polls === 1) { await gate; return first; } return carried; } });
        const pending = send({ data: { kind: "turn", requestId: "turn", actorId: "a", activationGeneration: 1n, events: [], budget: {} } });
        await Promise.resolve();
        await send({ data: { kind: "wakeTurn", actorId, activationGeneration: generation } });
        release();
        await pending;
        const result = posted.find((message) => message.kind === "result" && message.requestId === "turn") as { value: unknown; timings: { driveStopped: string } };
        const current = actorId === "a" && generation === 1n;
        expect(polls).toBe(current ? 1 : 2);
        expect(result.value).toEqual(current ? first : carried);
        expect(result.timings.driveStopped).toBe(carries ? "carried" : current ? "input" : "idle");
        expect(posted.filter((message) => message.kind === "result")).toHaveLength(1);
      }
    });

    it("propagates a guest cancel failure as an error result rather than silence", async () => {
      const { posted, send } = await workerContext(async () => {
        throw new Error("guest cancel trapped");
      });
      await send({ data: { kind: "cancelJob", requestId: "c2", actorId: "a", activationGeneration: 1n, job: 11n } });
      const result = posted.find((message) => message.kind === "result" && message.requestId === "c2");
      expect(result).toBeTruthy();
      expect(result?.ok).toBe(false);
    });
  });
}
