import { describe, expect, test } from "bun:test";
import { WORLD_NO_COMPONENT_IDS, worldInstancePosition, worldInstanceQuaternion } from "../../🧱️instance-layers/🧊️instance-node/🟦️.tsx";

describe("instance node props", () => {
  test("a record without a position gets the same grid slot array on every render while its index holds", () => {
    const record = { id: "a", x: 2 } as never;
    const first = worldInstancePosition(record, 3);
    expect(first).toEqual([2, 0, 0]);
    expect(worldInstancePosition(record, 3)).toBe(first);
    expect(worldInstancePosition(record, 4)).toEqual([2, 0, 0]);
    expect(worldInstancePosition({ id: "b" } as never, 5)).toEqual([5, 0, 0]);
  });

  test("a record with a position hands that very array to its node", () => {
    const position = [1, 2, 3] as const;
    expect(worldInstancePosition({ id: "a", position } as never, 0)).toBe(position);
  });

  test("a rotation becomes one quaternion per record object", () => {
    const record = { id: "a", rotation: [0, 0, 0, 1] } as never;
    expect(worldInstanceQuaternion(record)).toBe(worldInstanceQuaternion(record));
    expect(worldInstanceQuaternion({ id: "b" } as never)).toBeUndefined();
  });

  test("every instance without a component selection shares one empty set", () => {
    expect(WORLD_NO_COMPONENT_IDS.size).toBe(0);
    expect(WORLD_NO_COMPONENT_IDS).toBe(WORLD_NO_COMPONENT_IDS);
  });
});

describe("render boundaries", () => {
  test("the instances layer and its nodes are memoized components, so a host re-render with unchanged props renders none of them", async () => {
    const { WorldInstancesLayer } = await import("../../🧱️instance-layers/🟦️.tsx");
    const { WorldInstanceNode } = await import("../../🧱️instance-layers/🧊️instance-node/🟦️.tsx");
    const memo = Symbol.for("react.memo");
    expect((WorldInstancesLayer as unknown as { $$typeof: symbol }).$$typeof).toBe(memo);
    expect((WorldInstanceNode as unknown as { $$typeof: symbol }).$$typeof).toBe(memo);
  });
});
