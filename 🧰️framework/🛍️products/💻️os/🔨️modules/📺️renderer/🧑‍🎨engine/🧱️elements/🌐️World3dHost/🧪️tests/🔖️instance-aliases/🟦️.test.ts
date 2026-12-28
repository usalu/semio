/** 🔖️ Entity ids reach every instance that draws them, in the chrome and under a live gumball drag. */
import { expect, test } from "bun:test";
import { worldHoveredInstanceIds, worldInstanceAliases, worldInstanceIds } from "../../🧱️instance-layers/🔖️instance-aliases/🟦️.ts";
import { createWorldInstanceChromeStore } from "../../🧱️instance-layers/🪟️instance-chrome-store/🟦️.ts";
import fixture from "../../🧫️fixtures/🔖️instance-aliases.json";

const aliases = worldInstanceAliases(fixture.instances);

test("ids resolve to instance ids", () => {
  for (const { ids, expected } of fixture.cases) expect(worldInstanceIds(aliases, ids)).toEqual(expected);
});

test("hover resolves entities and leaves a lone instance to the single hovered id", () => {
  for (const { hoveredIds, hoveredId, expected } of fixture.hover) {
    const resolved = worldHoveredInstanceIds(aliases, hoveredIds, hoveredId);
    expect(resolved && [...resolved]).toEqual(expected);
  }
});

test("the chrome store paints every primitive of a selected node", () => {
  const store = createWorldInstanceChromeStore();
  store.setSnapshot({ selectedIds: new Set(worldInstanceIds(aliases, ["node-0"])), hoveredId: "node-1", hoveredIds: worldHoveredInstanceIds(aliases, null, "node-1"), hoveredKindId: null, previewInstanceIds: null });
  expect(["node-0-0", "node-0-1", "node-1-0"].map((id) => [store.isSelected(id), store.isHovered(id)])).toEqual([[true, false], [true, false], [false, true]]);
});
