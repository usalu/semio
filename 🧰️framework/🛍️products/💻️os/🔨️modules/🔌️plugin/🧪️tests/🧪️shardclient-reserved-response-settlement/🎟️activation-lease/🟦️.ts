/** 🎟️ The activation lease tests. */
import { loadActorActivationFixture } from "@semio-tech/framework-actor/testing/fixtures";
import { FakeShardWorker, afterSettle, flushAdmission } from "../🧰️settlement-test-kit/🟦️.ts";
import type { OutboundMessage, ShardClient, ShardClientSettlementTestKit } from "../🧰️settlement-test-kit/🟦️.ts";

/** 🎫 Registers the activation lease tests of the shard client. */
export function registerActivationLeaseTests(kit: ShardClientSettlementTestKit): void {
  const { BUDGET, captureFixtureInstance, describe, expect, harness, it, retireFixtureInstance, testSource } = kit;
  describe("ShardClient activation lease", () => {
    async function fixture() {
      const { readFileSync } = await import("node:fs");
      return JSON.parse(readFileSync(new URL("../🪪️activation/🧪️tests/🧫️fixtures/🔣️.json", testSource.url), "utf8")) as { actorId: string; instanceId: number; revocations: Array<{ action: string; expected: { activeBefore: boolean; activeAfter: boolean; newTurns: number } }> };
    }

    async function activate(client: ShardClient, worker: FakeShardWorker, actorId: string) {
      const pending = client.activate(actorId, "https://fixture.invalid/actor.js", [], BUDGET);
      await flushAdmission();
      const message = worker.sent.at(-1) as { requestId: string };
      worker.deliver({ kind: "result", requestId: message.requestId, ok: true, value: undefined });
      await pending;
      return client.captureActorActivation(actorId);
    }

    it("validates the neutral cases and captures only a ready immutable activation", async () => {
      const { default: Ajv } = await import("ajv");
      const { readFileSync } = await import("node:fs");
      const row = await fixture();
      
      
      const { client, workers } = harness(1);
      expect(() => client.captureActorActivation(row.actorId)).toThrow("actor-activation.not-ready");
      const pending = client.activate(row.actorId, "https://fixture.invalid/actor.js", [], BUDGET);
      await flushAdmission();
      expect(() => client.captureActorActivation(row.actorId)).toThrow("actor-activation.not-ready");
      workers[0]!.deliver({ kind: "result", requestId: (workers[0]!.sent[0] as { requestId: string }).requestId, ok: true, value: undefined });
      await pending;
      const lease = client.captureActorActivation(row.actorId);
      expect(Object.isFrozen(lease)).toBe(true);
      expect(lease.actorId).toBe(row.actorId);
      expect(lease.activationGeneration).toBe(1n);
      expect(() => lease.assertActive()).not.toThrow();
      expect(workers[0]!.sent).toHaveLength(1);
      client.dispose(row.actorId);
    });

    it("revokes each close loss or disposal without dispatching another operation", async () => {
      const { default: Ajv } = await import("ajv");
      const row = await fixture();
      const oracle = new Ajv();
      for (const test of row.revocations) {
        const { client, workers } = harness(1);
        const worker = workers[0]!;
        const lease = await activate(client, worker, row.actorId);
        lease.assertActive();
        const close = test.action.startsWith("close") ? await captureFixtureInstance(client, worker, row.actorId, row.instanceId) : null;
        const post = worker.postMessage.bind(worker);
        if (test.action === "close-refused") worker.postMessage = () => { throw new Error("fixture transport refused"); };
        if (close) {
          close.beginClose();
          if (test.action === "close-refused") await expect(close.close(BUDGET)).rejects.toThrow("fixture transport refused");
        }
        else if (test.action === "dispose") client.dispose(row.actorId);
        else if (test.action === "worker-error") worker.onerror?.(new Error("fixture worker lost"));
        else if (test.action === "terminate") client.terminate(0);
        else client.disposeAll();
        const before = worker.sent.length;
        let activeAfter = true;
        try { lease.assertActive(); } catch { activeAfter = false; }
        await expect(lease.turn([], BUDGET)).rejects.toThrow("actor-activation.revoked");
        const actual = { activeBefore: true, activeAfter, newTurns: worker.sent.length - before };
        expect(actual, test.action).toEqual(test.expected);
        
        if (close) {
          expect(close.progress().kind).toBe(test.action === "close" ? "closing" : "blocked");
          worker.postMessage = post;
          await retireFixtureInstance(worker, close);
          client.dispose(row.actorId);
        }
      }
    });

    it("never refreshes an old lease when the same actor name is activated again", async () => {
      const { actorId } = await fixture();
      const { client, workers } = harness(1);
      const old = await activate(client, workers[0]!, actorId);
      client.dispose(actorId);
      const fresh = await activate(client, workers[0]!, actorId);
      expect(fresh.activationGeneration).toBe(old.activationGeneration + 1n);
      expect(() => old.assertActive()).toThrow("actor-activation.revoked");
      expect(() => fresh.assertActive()).not.toThrow();
      client.dispose(actorId);
    });

    it("never refreshes an old lease after replacement of its worker at the same slot", async () => {
      const { actorId } = await fixture();
      const { client, workers } = harness(1);
      const old = await activate(client, workers[0]!, actorId);
      client.terminate(0);
      client.rebuild(0);
      const fresh = await activate(client, workers[1]!, actorId);
      expect(workers[1]!.index).toBe(workers[0]!.index);
      expect(() => old.assertActive()).toThrow("actor-activation.revoked");
      expect(() => fresh.assertActive()).not.toThrow();
      client.dispose(actorId);
    });

    it("permanently revokes a released route even when the same worker route is reacquired", async () => {
      const { actorId, instanceId } = await fixture();
      const { client, workers } = harness(2, { exclusiveShardCount: 1 });
      client.leaseExclusive(actorId);
      const operation = await activate(client, workers[1]!, actorId);
      const close = await captureFixtureInstance(client, workers[1]!, actorId, instanceId);
      client.releaseExclusive(actorId);
      expect(client.leaseExclusive(actorId)).toBe(1);
      expect(() => operation.assertActive()).toThrow("actor-activation.revoked");
      expect(() => client.captureActorActivation(actorId)).toThrow("actor-activation.revoked");
      close.beginClose();
      expect(close.progress().kind).toBe("closing");
      await retireFixtureInstance(workers[1]!, close);
      client.dispose(actorId);
    });

    it("keeps the old close root after moving operations onto an exclusive route", async () => {
      const { actorId, instanceId } = await fixture();
      const { client, workers } = harness(2, { exclusiveShardCount: 1 });
      const operation = await activate(client, workers[0]!, actorId);
      const close = await captureFixtureInstance(client, workers[0]!, actorId, instanceId);
      client.leaseExclusive(actorId);
      expect(() => operation.assertActive()).toThrow("actor-activation.revoked");
      close.beginClose();
      expect(workers[1]!.sent).toHaveLength(0);
      await retireFixtureInstance(workers[0]!, close);
      expect(close.progress().kind).toBe("complete");
      client.disposeAll();
    });

    it("disposes the captured worker after a moved or released route and preserves refusal for retry", async () => {
      const rows = await loadActorActivationFixture();
      
      const { default: Ajv } = await import("ajv");
      const oracle = new Ajv({ strict: true });
      
      for (const row of rows.disposals) {
        const { client, workers } = harness(2, { exclusiveShardCount: 1 });
        const original = workers[row.route === "released" ? 1 : 0]!;
        const other = workers[row.route === "released" ? 0 : 1]!;
        if (row.route === "released") client.leaseExclusive(rows.actorId);
        const operation = await activate(client, original, rows.actorId);
        const owner = await captureFixtureInstance(client, original, rows.actorId, rows.instanceId);
        if (row.route === "released") client.releaseExclusive(rows.actorId); else client.leaseExclusive(rows.actorId);
        expect(() => operation.assertActive()).toThrow("actor-activation.revoked");
        await retireFixtureInstance(original, owner);
        const route = client.shardIndexFor(rows.actorId);
        const post = original.postMessage.bind(original);
        if (row.refuseFirst) {
          original.postMessage = () => { throw new Error("fixture dispose refused"); };
          expect(() => client.dispose(rows.actorId)).toThrow("fixture dispose refused");
          expect(client.shardIndexFor(rows.actorId)).toBe(route);
          expect(owner.progress().kind).toBe("complete");
          await expect(client.activate(rows.actorId, "https://fixture.invalid/replacement.js", [], BUDGET)).rejects.toThrow("actor-close.activation-already-owned");
          original.postMessage = post;
        }
        client.dispose(rows.actorId);
        const isDisposal = (value: unknown): value is Extract<OutboundMessage, { kind: "dispose" }> => value !== null && typeof value === "object" && Reflect.get(value, "kind") === "dispose";
        const messages = original.sent.filter(isDisposal);
        expect(messages.length, row.route).toBe(row.expected.originalPosts);
        expect(other.sent.filter(isDisposal).length, row.route).toBe(row.expected.otherPosts);
        const routeReleased = client.shardIndexFor(rows.actorId) === undefined;
        const fresh = await activate(client, workers[0]!, rows.actorId);
        const originalBefore = original.sent.length;
        const otherBefore = other.sent.length;
        owner.dispose();
        expect(original.sent.slice(originalBefore)).toEqual([{ kind: "dispose", actorId: rows.actorId, activationGeneration: operation.activationGeneration }]);
        expect(other.sent.length).toBe(otherBefore);
        const afterCapturedDisposal = workers.reduce((count, worker) => count + worker.sent.length, 0);
        await expect(operation.turn([], BUDGET)).rejects.toThrow("actor-activation.revoked");
        let replacementActive = true;
        try { fresh.assertActive(); } catch { replacementActive = false; }
        const actual = { originalPosts: messages.length, otherPosts: other.sent.filter(isDisposal).length, sameGeneration: messages[0]?.activationGeneration === operation.activationGeneration, routeReleased, oldLeasePosts: workers.reduce((count, worker) => count + worker.sent.length, 0) - afterCapturedDisposal, replacementActive };
        expect(actual, JSON.stringify(row)).toEqual(row.expected);
        
        client.dispose(rows.actorId);
      }
    });

    it("refuses captured disposal before exact close and never addresses a replacement worker", async () => {
      const { client, workers } = harness(1);
      await activate(client, workers[0]!, "captured-dispose");
      const owner = await captureFixtureInstance(client, workers[0]!, "captured-dispose");
      expect(() => owner.dispose()).toThrow("actor-close.native-retirement-pending");
      await retireFixtureInstance(workers[0]!, owner);
      client.terminate(0);
      client.rebuild(0);
      const fresh = await activate(client, workers[1]!, "captured-dispose");
      const before = workers[1]!.sent.length;
      expect(() => owner.dispose()).toThrow("actor-close.worker-lost");
      expect(workers[1]!.sent.length).toBe(before);
      expect(() => fresh.assertActive()).not.toThrow();
      client.dispose("captured-dispose");
    });

    it("refuses a reply from a foreign or replaced worker incarnation", async () => {
      const { actorId } = await fixture();
      const { client, workers } = harness(2, { exclusiveShardCount: 1 });
      await activate(client, workers[0]!, actorId);
      client.terminate(0);
      client.rebuild(0);
      const lease = await activate(client, workers[2]!, actorId);
      let settled = false;
      const turning = lease.turn([], BUDGET).then((result) => { settled = true; return result; });
      const message = workers[2]!.sent.at(-1) as { requestId: string };
      for (const foreign of [workers[0]!, workers[1]!]) foreign.deliver({ kind: "result", requestId: message.requestId, ok: true, value: "foreign" });
      await Promise.resolve();
      await Promise.resolve();
      expect(settled).toBe(false);
      workers[2]!.deliver({ kind: "result", requestId: message.requestId, ok: true, value: "owned" });
      await expect(turning).resolves.toBe("owned");
      client.dispose(actorId);
    });

    it("rejects a settled result after close begins without acknowledging or releasing the close root", async () => {
      const { actorId, instanceId } = await fixture();
      const { client, workers } = harness(1);
      const worker = workers[0]!;
      const lease = await activate(client, worker, actorId);
      const close = await captureFixtureInstance(client, worker, actorId, instanceId);
      const turning = lease.turn([{ kind: "completed", payload: { req: 41n } }], BUDGET);
      const observed = afterSettle(turning, () => expect(turning).rejects.toThrow("actor-activation.revoked"));
      const turn = worker.sent.at(-1) as { requestId: string };
      const before = worker.sent.length;
      close.beginClose();
      worker.deliver({ kind: "result", requestId: turn.requestId, ok: true, value: { uiPatches: ["retained"] } });
      await observed;
      expect(worker.sent).toHaveLength(before);
      expect(close.progress().kind).toBe("closing");
      expect(() => client.dispose(actorId)).toThrow("actor-close.native-retirement-pending");
      await retireFixtureInstance(worker, close);
      client.dispose(actorId);
    });
    it("cuts a command page batch before its final crossing and accepts the retried page once", async () => {
      const { readFileSync } = await import("node:fs");
      const { default: equal } = await import("fast-deep-equal");
      const row = JSON.parse(readFileSync(new URL("../🪪️activation/🧪️tests/🧫️fixtures/📑️page-cut.json", testSource.url), "utf8"));
      const { client, workers } = harness(1);
      const worker = workers[0]!;
      const lease = await activate(client, worker, "page-cut");
      const page = kit.createShardCommandIngressPages({ owner: 1n, generation: 1n, commandIndex: 0, commandCount: 1, instance: 1, seq: 1n, command: Uint8Array.from(row.command) })[0]!;
      const events = row.events.map((n: number) => ({ kind: "message", payload: { n } }));
      const crossings = () => worker.sent.filter((message) => (message as OutboundMessage).kind === "turn") as Extract<OutboundMessage, {kind: "turn"}>[];
      const deliver = async () => {
        await flushAdmission();
        const last = crossings().at(-1)!;
        worker.deliver({ kind: "result", requestId: last.requestId, ok: true, value: { uiPatches: [{surface: "fixture"}], status: "idle" } });
        await flushAdmission();
      };
      const first = lease.turn(events, BUDGET, page);
      await deliver();
      expect(crossings()).toHaveLength(1);
      const initial = await first as { deferredEvents: number };
      const second = lease.turn([], BUDGET, page);
      await deliver();
      const final = await second as { deferredEvents: number };
      expect(equal([initial.deferredEvents, final.deferredEvents], row.deferred)).toBe(true);
      expect(equal(crossings().map((item) => [(item.events[0]!.payload as { n: number }).n, item.commandPage === page]), row.crossed)).toBe(true);
      client.dispose("page-cut");
    });

    it("cuts a batch at the first patch-producing event and crosses the rest, in order, on the next crossings", async () => {
      const row = await fixture();
      const { client, workers } = harness(1);
      const worker = workers[0]!;
      const lease = await activate(client, worker, row.actorId);
      const event = (n: number) => ({ kind: "message", payload: { n } }) as never;
      const answer = (patches: number) => ({ uiPatches: Array.from({ length: patches }, () => ({ surface: "s" })), uiPatchReceipt: null, effects: [], presence: [], status: "idle", nextWake: null, lifecycleReceipt: null, commandIngress: { tag: "idle" } });
      const crossings = () => worker.sent.filter((message) => (message as { kind: string }).kind === "turn") as unknown as { requestId: string; events: { payload: { n: number } }[] }[];
      const respond = async (value: unknown) => { await flushAdmission(); worker.deliver({ kind: "result", requestId: crossings().at(-1)!.requestId, ok: true, value }); };
      const first = lease.turn([event(1), event(2), event(3), event(4)], BUDGET) as Promise<{ status: unknown; uiPatches: unknown[]; deferredEvents?: number }>;
      await respond(answer(0));
      await respond(answer(1));
      const firstResult = await first;
      expect(crossings().map((crossing) => crossing.events.map((e) => e.payload.n))).toEqual([[1], [2]]);
      expect(firstResult.uiPatches).toHaveLength(1);
      expect(firstResult.status).toBe("more-work");
      expect(firstResult.deferredEvents).toBe(2);
      const second = lease.turn([], BUDGET) as Promise<{ status: unknown; uiPatches: unknown[] }>;
      await respond(answer(1));
      const secondResult = await second;
      expect(crossings().map((crossing) => crossing.events.map((e) => e.payload.n))).toEqual([[1], [2], [3]]);
      expect(secondResult.status).toBe("more-work");
      const third = lease.turn([event(5)], BUDGET) as Promise<{ status: unknown }>;
      await respond(answer(0));
      await respond(answer(0));
      const thirdResult = await third;
      expect(crossings().map((crossing) => crossing.events.map((e) => e.payload.n))).toEqual([[1], [2], [3], [4], [5]]);
      expect(thirdResult.status).toBe("idle");
      expect((thirdResult as { deferredEvents?: number }).deferredEvents).toBe(0);
      client.dispose(row.actorId);
    });
  });
}
