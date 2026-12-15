import { describe, expect, it } from "bun:test";
import { pendingWindowUiNode } from "@semio-tech/framework";
import { windowUiBodiesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧱️built-node-stores/🟦️.ts";
describe("window refresh bodies", () => {
 it("keeps existing bodies during pending refresh and updates changed bodies", () => {
  const first = pendingWindowUiNode();
  const old = { a: first };
  expect(windowUiBodiesV1(old, [["a", undefined]])).toBe(old);
  const added = windowUiBodiesV1(old, [["a", undefined], ["b", undefined]]);
  expect(added.a).toBe(first);
  expect(added.b).toBeDefined();
  const next = { ...first, activity: "busy" as const };
  const changed = windowUiBodiesV1(added, [["a", next], ["b", undefined]]);
  expect(changed.a).toBe(next);
  expect(changed.b).toBe(added.b);
  expect(windowUiBodiesV1(changed, [["a", { ...next }], ["b", undefined]])).toBe(changed);
 });
});
