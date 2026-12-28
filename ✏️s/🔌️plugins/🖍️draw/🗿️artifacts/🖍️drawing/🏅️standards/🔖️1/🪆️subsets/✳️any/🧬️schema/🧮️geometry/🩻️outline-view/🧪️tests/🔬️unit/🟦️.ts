/** 🧪️ Outline mapping and stroke-distance picking against the shared cases, cross-checked with Three.js curves. */
import { describe, expect, test } from "bun:test";
import { CubicBezierCurve, LineCurve, Vector2 } from "three";
import fixture from "../🧫️fixtures/🔣️.json";
import { imageOutline, OUTLINE_WIDTH_PX, outlineNode, OutlinePick, OutlineProbe, type OutlineNode, type OutlineSource } from "../../🟦️.ts";

const nodes = (fixture.sources as unknown as OutlineSource[]).map(outlineNode).filter((node): node is OutlineNode => node !== null);
const pick = (point: [number, number], tolerance: number, grant: number): string | null => {
  const job = new OutlinePick(point, tolerance, nodes.length);
  let turns = 0;
  while (!job.advance(nodes, grant)) expect(++turns).toBeLessThan(10_000);
  return job.found === null ? null : nodes[job.found]!.id;
};
const reference = ([x, y]: number[], tolerance: number): string | null => {
  for (const node of [...nodes].reverse()) {
    const [a, b, c, d, e, f] = node.transform;
    const at = ([px, py]: [number, number]) => new Vector2(a * px + c * py + e, b * px + d * py + f);
    let from: [number, number] = [0, 0], start: [number, number] = [0, 0];
    for (const segment of node.segments) {
      if (segment.kind === "move") { from = start = segment.to; continue; }
      const to = segment.kind === "close" ? start : segment.to;
      const curve = segment.kind === "cubic" ? new CubicBezierCurve(at(from), at(segment.ctrl1), at(segment.ctrl2), at(to)) : new LineCurve(at(from), at(to));
      if (curve.getSpacedPoints(4000).some((sample) => sample.distanceTo(new Vector2(x, y)) <= tolerance)) return node.id;
      from = to;
    }
  }
  return null;
};

describe("outline view", () => {
  test("hidden and empty layers have no outline, images a box with diagonals", () => {
    expect(OUTLINE_WIDTH_PX).toBe(fixture.width);
    expect(nodes.map((node) => node.id)).toEqual(fixture.shown);
    expect<unknown>(imageOutline(fixture.image.size as [number, number])).toEqual(fixture.image.segments);
    for (const node of nodes) expect(Object.keys(node).sort()).toEqual(["id", "segments", "transform"]);
  });
  test("rectangle and lasso regions hit what touches or lies inside", () => {
    for (const row of fixture.regions) {
      const hits = nodes.filter((node) => {
        const probe = new OutlineProbe(row.polygon as [number, number][]);
        let answer: boolean | null = null;
        for (let turn = 0; answer === null; turn++) {
          expect(turn).toBeLessThan(100);
          answer = probe.advance(node.transform, node.segments);
        }
        return answer;
      });
      expect(hits.map((node) => node.id)).toEqual(row.hits);
    }
  });
  test("picking by stroke distance only, in any grant", () => {
    for (const row of fixture.picks) {
      expect(reference(row.point, row.tolerance)).toBe(row.hit);
      for (const grant of [1, 7, 100_000]) expect(pick(row.point as [number, number], row.tolerance, grant)).toBe(row.hit);
    }
  });
});
