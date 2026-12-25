import { expect, test } from "bun:test";
import fixture from "./🧫️fixtures/🪪️node-ids-by-key.json" with { type: "json" };
import { createBuiltNodeStoreCacheV1 } from "../🟦️.ts";

type Tree = readonly [string, ...Tree[]];
type Authored = Parameters<ReturnType<typeof createBuiltNodeStoreCacheV1>["storeFor"]>[1];

const authored = ([key, ...children]: Tree): Authored =>
  ({ key, component: { type: "container", role: "plain" }, children: children.map(authored) }) as unknown as Authored;

/** 🪪️ A node keeps its id, and so its mounted view, while siblings come and go around it. */
test("a node keeps its id by key across reloads", () => {
  const cache = createBuiltNodeStoreCacheV1();
  const [first, ...later] = fixture.steps;
  const store = cache.storeFor(fixture.surface, authored(first!.tree as unknown as Tree));
  const ids = () => new Map([...store.getState().nodes.values()].map((record) => [record.key, record.id]));
  const kept = fixture.kept.map((key) => ids().get(key));
  for (const step of later) {
    cache.storeFor(fixture.surface, authored(step.tree as unknown as Tree));
    cache.flushPendingReloads();
    expect(fixture.kept.map((key) => ids().get(key)), step.name).toEqual(kept);
    const count = (tree: Tree): number => tree.slice(1).reduce<number>((sum, child) => sum + count(child as Tree), 1);
    expect(store.getState().nodes.size, step.name).toBe(count(step.tree as unknown as Tree));
  }
});
