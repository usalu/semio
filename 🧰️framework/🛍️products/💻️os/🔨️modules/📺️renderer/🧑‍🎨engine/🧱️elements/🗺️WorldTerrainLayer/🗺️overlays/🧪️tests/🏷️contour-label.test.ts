import { describe, expect, it } from "vitest";
import { Box2, BufferGeometry, CurvePath, DoubleSide, Float32BufferAttribute, LineCurve3, Mesh, MeshBasicMaterial, Raycaster, Vector2, Vector3 } from "three";
import fixture from "../../../../../../../../../🔨️modules/🗺️surface/🏔️terrain/🗺️overlay/🧪️tests/🧫️fixtures/🏷️contour-labels.json" with { type: "json" };
import { declutterTerrainContourLabels, terrainContourLabelOccluded, terrainContourLabelText } from "../🏷️contour-label.ts";

describe("terrain contour labels", () => {
  it("reads each elevation with the decimal mark of the language, and both for an unknown one", () => {
    for (const { elevation, en, de } of fixture.texts) {
      expect(terrainContourLabelText(elevation, "en-GB")).toBe(en);
      expect(terrainContourLabelText(elevation, "de")).toBe(de);
      expect(terrainContourLabelText(elevation, "")).toBe(en === de ? en : `${en} / ${de}`);
    }
  });

  it("hides exactly the anchors behind the terrain three.js ray casts", () => {
    const { grid: { spacing, heights }, cases } = fixture.occlusion;
    const columns = heights[0]!.length;
    const indices = heights.slice(1).flatMap((_, row) => heights[0]!.slice(1).flatMap((_, column) => {
      const at = row * columns + column;
      return [at, at + 1, at + columns + 1, at, at + columns + 1, at + columns];
    }));
    const geometry = new BufferGeometry();
    geometry.setAttribute("position", new Float32BufferAttribute(heights.flatMap((line, row) => line.flatMap((height, column) => [column * spacing, row * spacing, height])), 3));
    geometry.setIndex(indices);
    const terrain = new Mesh(geometry, new MeshBasicMaterial({ side: DoubleSide }));
    for (const { camera, anchor, hit, hidden } of cases) {
      const origin = new Vector3().fromArray(camera);
      const point = new Raycaster(origin, new Vector3().fromArray(anchor).sub(origin).normalize()).intersectObject(terrain)[0]?.point;
      expect(!!point).toBe(!!hit);
      point?.toArray().forEach((value, axis) => expect(value).toBeCloseTo(hit![axis]!, 3));
      expect(terrainContourLabelOccluded(camera, anchor, hit)).toBe(hidden);
    }
    geometry.dispose();
    terrain.material.dispose();
  });

  it("drops overlapping labels by line length, and keeps none that three.js boxes overlap", () => {
    for (const { candidates, kept } of fixture.declutter) {
      const typed = candidates as unknown as Parameters<typeof declutterTerrainContourLabels>[0];
      expect(declutterTerrainContourLabels(typed)).toEqual(kept);
      const boxes = typed.map(({ rect: [x, y, width, height] }) => new Box2(new Vector2(x, y), new Vector2(x + width, y + height)));
      const overlaps = (a: number, b: number) => {
        const shared = boxes[a]!.clone().intersect(boxes[b]!);
        return shared.max.x > shared.min.x && shared.max.y > shared.min.y;
      };
      kept.forEach((a) => kept.forEach((b) => expect(a !== b && overlaps(a, b)).toBe(false)));
      typed.forEach((_, index) => expect(kept.includes(index) || kept.some((other) => overlaps(other, index))).toBe(true));
    }
  });

  it("anchors on the arc midpoint three.js computes for the same segments", () => {
    for (const { segments, anchor } of fixture.anchors) {
      if (!anchor) continue;
      const path = new CurvePath<Vector3>();
      for (const [a, b] of segments) path.add(new LineCurve3(new Vector3().fromArray(a!), new Vector3().fromArray(b!)));
      const midpoint = path.getPoint(0.5)!.toArray();
      midpoint.forEach((value, axis) => expect(value).toBeCloseTo(anchor[axis]!, 6));
    }
  });
});
