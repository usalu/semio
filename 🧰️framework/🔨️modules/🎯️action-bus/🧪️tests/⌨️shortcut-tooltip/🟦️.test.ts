/** ⌨️ A utility's tooltip names its chord; one without a chord keeps its bare label. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import owners from "./owners.json";
import { deriveUtilityNodes } from "../../🟦️.ts";

test("the tooltip carries the chord and the label does not", () => {
  const nodes = deriveUtilityNodes("editor", "west", [{ id: "wall", label: "Wall", iconId: "square", shortcut: "W" }, { id: "slab", label: "Slab", iconId: "square" }]);
  expect(nodes.map((node) => node.kind === "toggle" && [node.label, node.title])).toEqual([["Wall", "Wall (W)"], ["Slab", "Slab"]]);
});

test("identical grouped utility IDs keep their owning window and activation generation", () => {
  using db = new Database(":memory:");
  const project = db.query(`
    SELECT json_extract(value, '$.id') AS utilityId, ?1 AS windowId
    FROM json_each(?2) ORDER BY key
  `);
  for (const owner of owners) {
    const specs = [{ id: "line", label: "Line", group: "draw", iconId: "square" }, { id: "rect", label: "Rectangle", group: "draw", groupLabel: "Drawing", iconId: "square" }] as const;
    expect(project.all(owner.window, JSON.stringify(specs))).toEqual(owner.args);
    for (const generation of [undefined, 0, 7]) {
      const [group] = deriveUtilityNodes("ctrl", owner.window, specs, owner.active, generation);
      if (group?.kind !== "collection") throw new Error("Missing utility collection");
      expect(group.label).toBe("Drawing");
      expect(group.children.map(node => node.kind === "toggle" && "onChange" in node && node.onChange.args)).toEqual(owner.args.map(args => generation === undefined ? args : { ...args, expectedGeneration: generation }));
      expect(group.children.map(node => node.kind === "toggle" && node.pressed)).toEqual(owner.args.map(args => args.utilityId === owner.active));
    }
  }
});
