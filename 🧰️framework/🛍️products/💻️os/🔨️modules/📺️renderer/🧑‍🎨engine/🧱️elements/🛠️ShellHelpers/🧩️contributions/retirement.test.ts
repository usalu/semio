import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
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
  publisher.retire(session);
  const replacement = await publisher.publish(session, { pack: "new" });
  gate.resolve();
  expect<readonly string[]>((await Promise.all([first, joined, queued])).map(x => x.status)).toEqual(fixture.retiredStatuses);
  expect<string>(replacement.status).toBe(fixture.newStatus);
  expect(calls).toEqual(["old", "new"]);
  expect(publisher.installedFor(session)).toBe("new");
});

test("a genuine crossing failure remains diagnostic after retirement", async () => {
  const gate = Promise.withResolvers<void>();
  const started = Promise.withResolvers<void>();
  const publisher = createContributionsPublisher({ registryGeneration: () => "x", buildPack: () => "x", install: async () => { started.resolve(); await gate.promise; } });
  const session = { ...receiver, instanceId: 8 };
  const run = publisher.publish(session, {});
  await started.promise; publisher.retire(session); gate.reject(new Error(fixture.faultReason));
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
  expect<readonly string[]>((await Promise.all([first, removed])).map(row => row.status)).toEqual(fixture.removalStatuses);
  expect(observed).toEqual(fixture.removalPacks);
  expect(publisher.installedFor(session)).toBe("[]");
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
  expect<readonly string[]>((await Promise.all([first, queued])).map(result => result.status)).toEqual(fixture.retiredStatuses.slice(0, 2));
  expect<string>((await replacement).status).toBe(fixture.newStatus);
  expect(observed).toEqual(["old", "new"]);
});

test("retiring a receiver leaves the same instance number in another plugin installed", async () => {
  const { instanceId, retire, retain } = fixture.sharedInstance;
  const oracle = new Database(":memory:");
  oracle.run("CREATE TABLE installed (plugin TEXT, instance INTEGER, pack TEXT, PRIMARY KEY (plugin, instance))");
  const publisher = createContributionsPublisher({ registryGeneration: () => "generation", buildPack: session => session.pluginId, install: async () => {} });
  try {
    for (const pluginId of [retire, retain]) {
      expect((await publisher.publish({ ...receiver, pluginId, instanceId }, {})).status).toBe("installed");
      oracle.run("INSERT INTO installed VALUES (?, ?, ?)", [pluginId, instanceId, pluginId]);
    }
    publisher.retire({ pluginId: retire, instanceId });
    oracle.run("DELETE FROM installed WHERE plugin = ? AND instance = ?", [retire, instanceId]);
    for (const pluginId of [retire, retain]) {
      const expected = oracle.query<{ pack: string }, [string, number]>("SELECT pack FROM installed WHERE plugin = ? AND instance = ?").get(pluginId, instanceId)?.pack ?? null;
      expect(publisher.installedFor({ pluginId, instanceId })).toBe(expected);
    }
  } finally { oracle.close(); }
});
