/** 💼️ The shard client job wire tests. */
import type { ShardClientSettlementTestKit } from "../🧰️settlement-test-kit/🟦️.ts";

/** 🧳 Registers the job wire tests of the shard client. */
export function registerJobWireTests(kit: ShardClientSettlementTestKit): void {
  const { activateActor, describe, expect, harness, it } = kit;
  describe("ShardClient job wire", () => {
    it("carries u64 job identities as bigint and settles start, step and cancel against the worker", async () => {
      const { client, workers } = harness(1);
      await activateActor(client, workers, "a");

      const activation = client.captureActorActivation("a");
      client.wakeTurn(activation);
      expect(workers[0]!.sent.at(-1)).toEqual({ kind: "wakeTurn", actorId: "a", activationGeneration: activation.activationGeneration });
      expect(() => client.wakeTurn({ actorId: "a", activationGeneration: activation.activationGeneration, assertActive: () => {} } as never)).toThrow("actor-lifecycle.activation-mismatch");
      const started = client.startJob(activation, 42n, "semio.puzzle3d.fill", new Uint8Array([1, 2, 3]));
      const startMessage = workers[0]!.sent.at(-1) as { readonly kind: string; readonly requestId: string; readonly activationGeneration: bigint; readonly job: unknown };
      expect(startMessage.kind).toBe("startJob");
      expect(startMessage.activationGeneration).toBe(activation.activationGeneration);
      expect(typeof startMessage.job).toBe("bigint");
      workers[0]!.deliver({ kind: "result", requestId: startMessage.requestId, ok: true, value: undefined });
      await started;

      const stepped = client.stepJob(activation, 42n, { fuel: 4000n, deadlineMs: 8 });
      const stepMessage = workers[0]!.sent.at(-1) as { readonly kind: string; readonly requestId: string; readonly job: unknown; readonly budget: { readonly fuel: unknown } };
      expect(stepMessage.kind).toBe("stepJob");
      expect(stepMessage.activationGeneration).toBe(activation.activationGeneration);
      expect(typeof stepMessage.job).toBe("bigint");
      expect(typeof stepMessage.budget.fuel).toBe("bigint");
      workers[0]!.deliver({ kind: "result", requestId: stepMessage.requestId, ok: true, value: { status: "done", value: new Uint8Array([9]) } });
      expect(await stepped).toEqual({ status: "done", value: new Uint8Array([9]) });

      const cancelled = client.cancelJob(activation, 42n);
      const cancelMessage = workers[0]!.sent.at(-1) as { readonly kind: string; readonly requestId: unknown; readonly activationGeneration: bigint; readonly job: unknown };
      expect(cancelMessage.kind).toBe("cancelJob");
      expect(cancelMessage.activationGeneration).toBe(activation.activationGeneration);
      expect(typeof cancelMessage.requestId).toBe("string");
      expect(typeof cancelMessage.job).toBe("bigint");
      workers[0]!.deliver({ kind: "result", requestId: cancelMessage.requestId as string, ok: true, value: { status: "done", value: new Uint8Array([5]) } });
      expect(await cancelled).toEqual({ status: "done", value: new Uint8Array([5]) });
      const malformed = client.cancelJob(activation, 42n);
      const badMessage = workers[0]!.sent.at(-1) as { readonly requestId: string };
      workers[0]!.deliver({ kind: "result", requestId: badMessage.requestId, ok: true, value: { status: "done" } });
      await expect(malformed).rejects.toThrow("shard-job.cancel-result-invalid");
      client.disposeAll();
    });
  });
}
