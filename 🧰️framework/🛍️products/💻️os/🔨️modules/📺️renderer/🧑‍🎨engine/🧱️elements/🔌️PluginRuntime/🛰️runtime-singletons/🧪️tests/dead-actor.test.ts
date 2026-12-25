import { expect, test } from "bun:test";
import { createActorTrapRegistryV1 } from "../actor-trap.ts";
import { createDeadActorRouterV1 } from "../dead-actor.ts";

function fixture() {
  const recovered: string[] = [], panel: string[] = [], instances = new Set(["bim#1"]);
  const traps = createActorTrapRegistryV1({ pluginOfActor: () => undefined, client: () => ({ shardIndexFor: () => 0, terminate: () => [], rebuild: () => {} }), shardLost: () => {} });
  traps.subscribe((plugin) => panel.push(plugin.actorId));
  const router = createDeadActorRouterV1({
    release: (actorId) => instances.delete(actorId) ? [{ pluginId: "bim", instanceId: 1, actorId }] : [],
    recover: (actorId) => { recovered.push(actorId); },
    creationCrashed: (actorId, message) => traps.trapped(actorId, message),
  });
  return { recovered, panel, router };
}

test("a crash of a running instance is recovered and raises no panel", () => {
  const { recovered, panel, router } = fixture();
  router.dead("bim#1", "unreachable");
  expect([recovered, panel]).toEqual([["bim#1"], []]);
});

test("a crash while an instance is being created raises the panel and recovers nothing", () => {
  const { recovered, panel, router } = fixture();
  router.dead("bim#2", "unreachable");
  expect([recovered, panel]).toEqual([[], ["bim#2"]]);
});

test("a successor that crashes during the recovery raises no second answer, and a later one does", () => {
  const { panel, router } = fixture();
  router.setRecovering("bim", true);
  router.dead("bim#2", "unreachable");
  router.setRecovering("bim", false);
  router.dead("bim#3", "unreachable");
  expect(panel).toEqual(["bim#3"]);
});
