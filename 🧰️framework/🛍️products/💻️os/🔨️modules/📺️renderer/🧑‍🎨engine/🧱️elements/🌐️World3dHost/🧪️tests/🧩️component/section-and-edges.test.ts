/** ✂️ The cut outline lies on the plane and matches the box three.js would cut; wide edges get their segment ends; hidden edges show only when see-through. */
import { describe, expect, it } from "vitest";
import { BoxGeometry, Mesh, Plane, Vector3 } from "three";
import { world3dSectionCapExpression, world3dSectionOutline } from "../../📏️modelling/🟦️.tsx";
import { world3dFaceHandles, world3dSegmentPoints } from "../../🧱️instance-layers/🧊️instance-node/🟦️.tsx";
import { world3dComponentOccluded } from "../../🔗️instance-selection/🟦️.ts";
import { worldShadingShowsHiddenEdgesV1 } from "../../🔭️scene-schema/🟦️.ts";

describe("section outline", () => {
  it("runs around a cut box on the plane", () => {
    const solid = new Mesh(new BoxGeometry(2, 4, 6));
    solid.position.set(1, 0, 0);
    const plane = new Plane(new Vector3(0, 0, -1), 1);
    const points = world3dSectionOutline([solid], plane);
    let length = 0;
    const seen = { x: [Infinity, -Infinity], y: [Infinity, -Infinity] };
    for (let at = 0; at < points.length; at += 6) {
      const a = new Vector3().fromArray(points, at);
      const b = new Vector3().fromArray(points, at + 3);
      length += a.distanceTo(b);
      for (const end of [a, b]) {
        expect(plane.distanceToPoint(end)).toBeCloseTo(0, 6);
        seen.x = [Math.min(seen.x[0]!, end.x), Math.max(seen.x[1]!, end.x)];
        seen.y = [Math.min(seen.y[0]!, end.y), Math.max(seen.y[1]!, end.y)];
      }
    }
    expect(length).toBeCloseTo(12, 6);
    expect(seen).toEqual({ x: [0, 2], y: [-2, 2] });
  });

  it("is empty when the plane misses", () => {
    expect(world3dSectionOutline([new Mesh(new BoxGeometry(1, 1, 1))], new Plane(new Vector3(0, 0, 1), -5))).toHaveLength(0);
  });

  it("paints a neutral cap as poché and keeps another tone", () => {
    expect(world3dSectionCapExpression("neutral")).toContain("--foreground");
    expect(world3dSectionCapExpression("neutral")).toContain("--panel");
    expect(world3dSectionCapExpression("primary")).not.toContain("--panel");
  });
});

describe("edges", () => {
  it("takes two ends per segment", () => {
    expect(world3dSegmentPoints(new Float32Array([0, 0, 0, 1, 0, 0, 1, 1, 0, 1, 2, 0]))).toEqual([[0, 0, 0], [1, 0, 0], [1, 1, 0], [1, 2, 0]]);
  });

  it("shows hidden edges only in the see-through modes", () => {
    expect(["shaded", "shadedEdges", null, undefined].map(worldShadingShowsHiddenEdgesV1)).toEqual([false, false, false, false]);
    expect(["xray", "wireframe"].map(worldShadingShowsHiddenEdgesV1)).toEqual([true, true]);
  });
});

describe("component picking through faces", () => {
  const solid = { userData: { world3dSolid: true } };
  const line = { userData: {} };

  it("lets the event pass a face that takes nothing", () => {
    expect(world3dFaceHandles({ edge: true, exclusive: true }, false, 0, [4])).toBe(false);
    expect(world3dFaceHandles({ face: true, exclusive: true }, false, 0, [4])).toBe(true);
    expect(world3dFaceHandles({ face: true, exclusive: true }, false, null, [4])).toBe(false);
    expect(world3dFaceHandles({}, true, null, undefined)).toBe(true);
  });

  it("refuses an edge hidden behind a surface and takes one on it", () => {
    expect(world3dComponentOccluded([{ distance: 8, object: solid }, { distance: 10, object: line }], 10)).toBe(true);
    expect(world3dComponentOccluded([{ distance: 9.9, object: solid }, { distance: 10, object: line }], 10)).toBe(false);
    expect(world3dComponentOccluded([{ distance: 8, object: line }], 10)).toBe(false);
  });
});
