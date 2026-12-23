/** ✋️ The provisional mark takes its own shape at each zoom level. */
import { describe, expect, it } from "bun:test";
import { provisionalMarks, provisionalNodes } from "../../../✋️provisional/🟦️.tsx";
import fixture from "../../🧫️fixtures/✋️provisional/🔣️.json";

describe("provisional marks", () => {
  const ids = provisionalNodes(JSON.stringify(fixture.capabilities));
  const frame = { camera: fixture.camera, labels: fixture.labels } as unknown as Parameters<typeof provisionalMarks>[1];

  it("reads the nodes the scene names", () => {
    expect(ids).toEqual(fixture.capabilities.evaluation.provisional);
    expect(provisionalNodes(undefined)).toEqual([]);
  });

  it("frames a written value, rules under a title and dots an unwritten node", () => {
    expect(provisionalMarks(ids, frame, fixture.size, JSON.stringify({ layout: fixture.layout }))).toEqual(fixture.marks as ReturnType<typeof provisionalMarks> as never);
  });
});
