/** 🧪️ Tidying comments and frames against the cases the guest reads too, with polygon-clipping as an independent overlap check. */

import polygonClipping from "polygon-clipping";
import { describe, expect, it } from "vitest";
import data from "../../../../../../../../../../../✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🗒️annotations/🧹️tidy/🧫️cases.json";
import type { Annotation, Rect } from "../../🟦️.ts";
import { tidyAnnotations, tidyFollowRows, type TidyNode } from "../🟦️.ts";

const ring = (rect: Rect): [number, number][] => [[rect.left, rect.top], [rect.left + rect.width, rect.top], [rect.left + rect.width, rect.top + rect.height], [rect.left, rect.top + rect.height], [rect.left, rect.top]];
const covers = (a: Rect, b: Rect): boolean => polygonClipping.intersection([ring(a)], [ring(b)]).length > 0;
const rectOf = (node: TidyNode, at: { x: number; y: number }): Rect => ({ left: at.x - node.width / 2, top: at.y - node.height / 2, width: node.width, height: node.height });
const movesOf = (moves: Record<string, number[]>) => new Map(Object.entries(moves).map(([id, [x, y]]) => [id, { x: x!, y: y! }]));

describe("tidy with comments and frames", () => {
  for (const row of data.cases) {
    it(row.name, () => {
      const tidied = tidyAnnotations(data.nodes, row.annotations as Annotation[], movesOf(row.moves as unknown as Record<string, number[]>));
      expect(Object.fromEntries([...tidied.annotations].map(([id, rect]) => [id, [rect.left, rect.top, rect.width, rect.height]]))).toEqual(row.expected.annotations);
      expect(Object.fromEntries([...tidied.nodes].map(([id, at]) => [id, [at.x, at.y]]))).toEqual(row.expected.nodes);
    });
  }

  it("leaves no overlap in a crowded layout and writes it as rows of one edit", () => {
    const nodes: TidyNode[] = Array.from({ length: 2000 }, (_, at) => ({ id: `n${at}`, x: (at % 40) * 260, y: Math.floor(at / 40) * 160, width: 200, height: 120 }));
    const annotations: Annotation[] = Array.from({ length: 200 }, (_, at) => {
      const first = nodes[at * 10]!;
      return at % 2 === 0
        ? { id: `f${at}`, kind: "canvasFrame", x: first.x - 124, y: first.y - 100, width: 508, height: 184, text: "", color: "blue" }
        : { id: `c${at}`, kind: "canvasComment", x: first.x - 100, y: first.y - 140, width: 200, height: 60, text: "", color: "yellow" };
    });
    const moves = new Map(nodes.map((node, at) => [node.id, { x: ((at * 7) % 40) * 260, y: Math.floor(((at * 7) % 2000) / 40) * 160 }]));
    const tidied = tidyAnnotations(nodes, annotations, moves);
    const placed = [...tidied.annotations.entries()];
    const boxes = nodes.map((node) => rectOf(node, tidied.nodes.get(node.id)!));
    for (const [id, rect] of placed.filter(([id]) => id.startsWith("c"))) expect(boxes.filter((box) => covers(box, rect)), id).toEqual([]);
    for (let at = 0; at < 200; at += 20) {
      const frame = tidied.annotations.get(`f${at}`)!;
      for (const node of [nodes[at * 10]!, nodes[at * 10 + 1]!]) {
        const to = tidied.nodes.get(node.id)!;
        expect(to.x >= frame.left && to.x <= frame.left + frame.width && to.y >= frame.top && to.y <= frame.top + frame.height).toBe(true);
      }
    }
    const rows = tidyFollowRows(nodes, annotations, [{ operation: "move", gestureId: "g", nodeIds: ["n0"], dx: 0, dy: 900 }], "tidy");
    expect(rows.every((row) => ["move", "setNodeParam"].includes(row.operation))).toBe(true);
    expect(rows.some((row) => row.operation === "setNodeParam" && row.nodeId === "f0" && row.key === "height")).toBe(true);
  });
});
