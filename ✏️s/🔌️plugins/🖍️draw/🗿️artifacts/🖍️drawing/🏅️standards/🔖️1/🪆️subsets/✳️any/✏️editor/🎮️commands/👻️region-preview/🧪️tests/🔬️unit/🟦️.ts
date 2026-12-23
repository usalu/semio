import { expect, test } from "bun:test";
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
