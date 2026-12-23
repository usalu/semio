/** 🧪️ Free placement and drop rows against shared scenes; an exhaustive integer search is the oracle for the nearest free spot. */

import { describe, expect, it } from "vitest";
import fixture from "../🧫️fixtures/🔣️.json";
import { droppedNodeRows, freeGraphPosition, graphBoxesOverlap, NODE_GRAPH_PLACEMENT_GAP, type GraphBox } from "../🟦️.ts";

const clear = (box: GraphBox) => fixture.nodes.every((node) => !graphBoxesOverlap(box, node, NODE_GRAPH_PLACEMENT_GAP));

describe("node graph placement", () => {
  it.each(fixture.positions)("$name", ({ box }) => {
    const found = freeGraphPosition(box, fixture.nodes);
    const distance = Math.hypot(found.x - box.x, found.y - box.y);
    if (fixture.nodes.every((node) => !graphBoxesOverlap(box, node))) return expect(found).toEqual({ x: box.x, y: box.y });
    expect(clear({ ...box, ...found })).toBe(true);
    let nearest = Infinity;
    for (let dx = -250; dx <= 250; dx += 1) for (let dy = -250; dy <= 250; dy += 1) if (Math.hypot(dx, dy) < nearest && clear({ ...box, x: box.x + dx, y: box.y + dy })) nearest = Math.hypot(dx, dy);
    expect(distance).toBeCloseTo(nearest, 0);
  });

  it.each(fixture.drops)("dropped $name", ({ rows, operations }) => {
    const result = droppedNodeRows(rows, fixture.nodes, fixture.edges);
    expect(result.map((row) => row.operation)).toEqual(operations);
    const move = result.at(-1)! as { readonly nodeIds: readonly string[]; readonly dx: number; readonly dy: number };
    const node = fixture.nodes.find((entry) => entry.id === move.nodeIds[0])!;
    const landed = { ...node, x: node.x + move.dx, y: node.y + move.dy };
    expect(fixture.nodes.filter((entry) => entry.id !== node.id).some((entry) => graphBoxesOverlap(landed, entry))).toBe(false);
  });
});
