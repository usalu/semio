/** 🧪️ The offset step against the shared cases; `three` independently measures the distance of each anchor to the source. */
import { expect, test } from "bun:test";
import { Line3, Vector3 } from "three";
import fixture from "../🧫️fixtures/🔣️.json";
import { gatherParallel, Parallel } from "../../🟦️.ts";

test("steps match the shared cases", () => {
  for (const row of fixture.cases) {
    const step = new Parallel(row.path as never, row.distance, row.join as "miter", fixture.tolerance);
    while (!step.advance());
    expect(step.progress()).toEqual([1, 1]);
    const anchors = step.segments.flatMap(segment => (segment.kind === "close" ? [] : [new Vector3(...segment.to, 0)]));
    expect(anchors[0]!.distanceTo(new Vector3(...row.ends[0] as [number, number], 0))).toBeLessThan(0.06);
    expect(anchors.at(-1)!.distanceTo(new Vector3(...row.ends[1] as [number, number], 0))).toBeLessThan(0.06);
    const source = row.path.map(segment => new Vector3(...segment.to as [number, number], 0));
    const edges = source.slice(1).map((to, k) => new Line3(source[k]!, to));
    for (const anchor of anchors) expect(Math.min(...edges.map(edge => edge.closestPointToPoint(anchor, true, new Vector3()).distanceTo(anchor)))).toBeGreaterThan(row.distances - 0.06);
  }
});

test("gathering refuses and passes on as the Rust step does", () => {
  for (const row of fixture.gather) {
    const path = [{ kind: "move", to: [0, 0] }, { kind: "line", to: [10, 0] }, { kind: "line", to: [10, 10] }, ...(row.closed ? [{ kind: "close" }] : [])];
    let answer: string;
    try { answer = gatherParallel(path as never, row.side, row.distance, row.join, fixture.tolerance) ? "job" : "region"; } catch (refusal) { answer = (refusal as Error).message; }
    expect(answer).toBe(row.expected);
  }
});
