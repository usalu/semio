import { expect, test } from "bun:test";
import { createCanvas, Path2D } from "@napi-rs/canvas";
import { outlineSegments, RegionPreviews, type PreviewPoint } from "../../🟦️.ts";
import fixture from "../🧫️fixtures/🔣️.json";

test("preview: the lifecycle follows the shared steps", () => {
  const previews = new RegionPreviews(), tickets = new Map<string, number>();
  for (const step of fixture.steps as any[]) {
    if (step.do === "begin") tickets.set(step.as, previews.begin(step.instance, step.revision, step.request));
    else if (step.do === "finish") expect(previews.finish(step.instance, tickets.get(step.ticket)!, step.rings)).toBe(step.expect);
    else if (step.do === "outlines") expect(previews.outlines(step.instance, step.revision, step.selection).length).toBe(step.expect);
    else if (step.do === "request") expect(previews.request(step.instance, step.revision)).toEqual(step.expect);
    else expect(previews.cancel(step.instance)).toBe(step.expect);
  }
});

test("preview: oversized previews keep every n-th point", () => {
  const [segments] = outlineSegments([fixture.decimation.ring as PreviewPoint[]], fixture.decimation.limit);
  expect(segments!.flatMap((segment) => segment.kind === "close" ? [] : [segment.to])).toEqual(fixture.decimation.points as PreviewPoint[]);
});

test("preview: the point budget spans all rings", () => {
  const result = outlineSegments(fixture.budget.rings as PreviewPoint[][], fixture.budget.limit);
  expect(result.map((ring) => ring.flatMap((segment) => segment.kind === "close" ? [] : [segment.to]))).toEqual(fixture.budget.points);
  const actual = new Path2D();
  for (const ring of result) for (const segment of ring) {
    if (segment.kind === "move") actual.moveTo(...segment.to);
    else if (segment.kind === "line") actual.lineTo(...segment.to);
    else actual.closePath();
  }
  const expected = new Path2D(fixture.budget.points.map(([start, ...rest]) =>
    "M" + start!.join(",") + rest.map((point) => "L" + point.join(",")).join("") + "Z",
  ).join(" "));
  const pixels = (path: Path2D) => {
    const context = createCanvas(32, 8).getContext("2d");
    context.setTransform(4, 0, 0, 4, 2, 4);
    context.stroke(path);
    return context.getImageData(0, 0, 32, 8).data;
  };
  const painted = pixels(expected);
  expect(painted.some((value, index) => index % 4 === 3 && value > 0)).toBe(true);
  expect(pixels(actual)).toEqual(painted);
});
