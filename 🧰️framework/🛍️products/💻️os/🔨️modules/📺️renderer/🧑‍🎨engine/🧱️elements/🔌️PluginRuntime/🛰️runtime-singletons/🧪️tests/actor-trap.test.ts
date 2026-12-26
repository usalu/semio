import { expect, test } from "bun:test";
import { createActorTrapRegistryV1 } from "../actor-trap.ts";

function fixture() {
  const calls: unknown[][] = [];
  const registry = createActorTrapRegistryV1({
    pluginOfActor: (actorId) => actorId.startsWith("remodel#") ? "remodel" : undefined,
    client: () => ({ shardIndexFor: () => 2, terminate: (index, detail) => { calls.push(["terminate", index, detail]); return ["remodel#1", "other#1"]; }, rebuild: (index) => { calls.push(["rebuild", index]); } }),
    shardLost: (index, actorIds) => { calls.push(["lost", index, actorIds]); },
  });
  return { calls, registry };
}

test("a trapped app instance is announced once and nothing restarts by itself", () => {
  const { calls, registry } = fixture(), seen: string[] = [];
  registry.subscribe((plugin) => seen.push(plugin.pluginId));
  registry.trapped("remodel#1", "unreachable");
  registry.trapped("remodel#1", "unreachable");
  registry.trapped("extension#request", "unreachable");
  expect(seen).toEqual(["remodel"]);
  expect(calls).toEqual([]);
});

test("restart loses the trapped worker, rebuilds it and hands its actors to recovery, once", () => {
  const { calls, registry } = fixture();
  registry.trapped("remodel#1", "unreachable");
  expect(registry.restart("other")).toBe(false);
  expect(registry.restart("remodel")).toBe(true);
  expect(calls).toEqual([["terminate", 2, "plugin.actor-trapped: unreachable"], ["rebuild", 2], ["lost", 2, ["remodel#1", "other#1"]]]);
  expect(registry.restart("remodel")).toBe(false);
});

test("an instance that trapped while being created is announced, loses its worker and asks for a reload", () => {
  const calls: unknown[] = [];
  const registry = createActorTrapRegistryV1({ pluginOfActor: () => undefined, client: () => ({ shardIndexFor: () => 0, terminate: () => ["remodel#1"], rebuild: () => { calls.push("rebuild"); } }), shardLost: () => { calls.push("lost"); } });
  const seen: boolean[] = [];
  registry.subscribe((plugin) => seen.push(plugin.live));
  registry.trapped("remodel#1", "unreachable");
  expect(seen).toEqual([false]);
  expect(registry.restart("remodel")).toBe(false);
  expect(calls).toEqual(["rebuild", "lost"]);
});

test("a vanished trapped actor asks for plugin reload instead of claiming recovery", () => {
  const calls: string[] = [];
  const registry = createActorTrapRegistryV1({
    pluginOfActor: () => "forms",
    client: () => ({ shardIndexFor: () => undefined, terminate: () => { calls.push("terminate"); return []; }, rebuild: () => { calls.push("rebuild"); } }),
    shardLost: () => { calls.push("lost"); },
  });
  registry.trapped("forms#1", "trap before revisit");
  expect(registry.restart("forms")).toBe(false);
  expect(calls).toEqual([]);
});

test("one rebuilt shard can recover multiple trapped actors", () => {
  const mapped = new Set(["forms#1", "forms#2"]), calls: number[] = [];
  const registry = createActorTrapRegistryV1({
    pluginOfActor: (id) => mapped.has(id) ? "forms" : undefined,
    client: () => ({ shardIndexFor: (id) => mapped.has(id) ? 2 : undefined, terminate: () => { const lost = [...mapped]; mapped.clear(); return lost; }, rebuild: (index) => { calls.push(index); } }),
    shardLost: () => {},
  });
  registry.trapped("forms#1", "first");
  registry.trapped("forms#2", "second");
  expect(registry.restart("forms")).toBe(true);
  expect(calls).toEqual([2]);
});

test("a partial shard recovery requests a full plugin reload", () => {
  const registry = createActorTrapRegistryV1({
    pluginOfActor: () => "forms",
    client: () => ({ shardIndexFor: (id) => id === "forms#1" ? 2 : undefined, terminate: () => ["forms#1"], rebuild: () => {} }),
    shardLost: () => {},
  });
  registry.trapped("forms#1", "first");
  registry.trapped("forms#2", "second");
  expect(registry.restart("forms")).toBe(false);
});
