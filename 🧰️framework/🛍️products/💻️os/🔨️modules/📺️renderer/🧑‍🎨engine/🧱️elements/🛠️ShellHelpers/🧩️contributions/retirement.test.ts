import { expect, test } from "bun:test";
import { createContributionsPublisher } from "./🟦️.ts";
import fixture from "./retirement.json" with { type: "json" };

const receiver = { pluginId: "process", appId: "process3d", consumedTopics: ["process.machines"] };

test("retirement settles joined and queued deliveries without poisoning the replacement", async () => {
  const gate = Promise.withResolvers<void>();
  const started = Promise.withResolvers<void>();
  const calls: string[] = [];
  const publisher = createContributionsPublisher<{ pack: string }>({ registryGeneration: e => e.pack, buildPack: (_, e) => e.pack, install: async (_, pack) => { calls.push(pack); if (pack === "old") { started.resolve(); await gate.promise; } } });
  const session = { ...receiver, instanceId: 7 };
  const first = publisher.publish(session, { pack: "old" });
  await started.promise;
  const joined = publisher.publish(session, { pack: "old" });
  const queued = publisher.publish(session, { pack: "queued" });
  publisher.retire(7);
  const replacement = await publisher.publish(session, { pack: "new" });
  gate.resolve();
  expect((await Promise.all([first, joined, queued])).map(x => x.status)).toEqual(fixture.retiredStatuses);
  expect(replacement.status).toBe(fixture.newStatus);
  expect(calls).toEqual(["old", "new"]);
  expect(publisher.installedFor(7)).toBe("new");
});

test("a genuine crossing failure remains diagnostic after retirement", async () => {
  const gate = Promise.withResolvers<void>();
  const started = Promise.withResolvers<void>();
  const publisher = createContributionsPublisher({ registryGeneration: () => "x", buildPack: () => "x", install: async () => { started.resolve(); await gate.promise; } });
  const run = publisher.publish({ ...receiver, instanceId: 8 }, {});
  await started.promise; publisher.retire(8); gate.reject(new Error(fixture.faultReason));
  expect(await run).toEqual({ status: "failed", reason: fixture.faultReason });
});

test("a failed active crossing is shared and the receiver can retry", async () => {
  const gate = Promise.withResolvers<void>();
  const started = Promise.withResolvers<void>();
  let attempts = 0;
  const publisher = createContributionsPublisher({ registryGeneration: () => "x", buildPack: () => "x", install: async () => { if (++attempts === 1) { started.resolve(); await gate.promise; } } });
  const session = { ...receiver, instanceId: 9 };
  const first = publisher.publish(session, {}); await started.promise;
  const joined = publisher.publish(session, {}); gate.reject(new Error(fixture.faultReason));
  expect(await Promise.all([first, joined])).toEqual([{ status: "failed", reason: fixture.faultReason }, { status: "failed", reason: fixture.faultReason }]);
  expect((await publisher.publish(session, {})).status).toBe("installed");
  expect(attempts).toBe(2);
});

test("removing contributions during the first crossing queues the empty pack", async () => {
  const gate = Promise.withResolvers<void>(), started = Promise.withResolvers<void>();
  const observed: string[] = [];
  const publisher = createContributionsPublisher<{ pack: string }>({ registryGeneration: e => e.pack, buildPack: (_, e) => e.pack, install: async (_, pack) => { observed.push(pack); if (pack === "old") { started.resolve(); await gate.promise; } } });
  const session = { ...receiver, instanceId: 10 };
  const first = publisher.publish(session, { pack: "old" }); await started.promise;
  const removed = publisher.publish(session, { pack: "[]" }); gate.resolve();
  expect((await Promise.all([first, removed])).map(row => row.status)).toEqual(fixture.removalStatuses);
  expect(observed).toEqual(fixture.removalPacks);
  expect(publisher.installedFor(10)).toBe("[]");
});

test("a detached contributor settles on its own lease when another owner takes the instance ID", async () => {
  const started = Promise.withResolvers<void>();
  const gate = Promise.withResolvers<void>();
  const observed: string[] = [];
  const publisher = createContributionsPublisher<{ pack: string }>({
    registryGeneration: ({ pack }) => pack,
    buildPack: (_, { pack }) => pack,
    install: async (_, pack) => {
      observed.push(pack);
      if (pack === "old") { started.resolve(); await gate.promise; }
    },
  });
  const session = { ...receiver, instanceId: 11 };
  let mounted = true;
  const old = { owner: {}, isCurrent: () => mounted };
  const first = publisher.publish(session, { pack: "old" }, old);
  await started.promise;
  const queued = publisher.publish(session, { pack: "queued" }, old);
  mounted = false;
  const replacement = publisher.publish(session, { pack: "new" }, { owner: {}, isCurrent: () => true });
  gate.resolve();
  expect((await Promise.all([first, queued])).map(result => result.status)).toEqual(fixture.retiredStatuses.slice(0, 2));
  expect((await replacement).status).toBe(fixture.newStatus);
  expect(observed).toEqual(["old", "new"]);
});
