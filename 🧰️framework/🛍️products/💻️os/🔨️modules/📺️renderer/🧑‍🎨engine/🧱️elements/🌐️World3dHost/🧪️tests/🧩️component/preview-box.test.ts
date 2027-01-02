/** 📦️ A box preview draws the twelve real edges of the shared unit box, placed as three.js composes its transform. */
import { describe, expect, it } from "vitest";
import { BoxGeometry, BufferGeometry, EdgesGeometry, Euler, LineBasicMaterial, LineSegments, Matrix4, Quaternion, Vector3 } from "three";
import fixture from "../🧫️fixtures/📦️preview-box.json";
import { EngagementPreviewLayer, world3dPreviewBoxTransform, world3dPreviewUnitBox } from "../../🎯️marquee-and-bridges/🟦️.tsx";
import { resolveWorld3dToneHex } from "../../📏️modelling/🟦️.tsx";

type Case = { readonly name: string; readonly cornerA: [number, number, number]; readonly cornerB: [number, number, number]; readonly height?: number; readonly yaw?: number; readonly low: number[]; readonly high: number[] };

describe("box preview", () => {
  it("shares one unit box whose outline has no face diagonal", () => {
    const { box, edges } = world3dPreviewUnitBox();
    expect(world3dPreviewUnitBox().box).toBe(box);
    const points = edges.getAttribute("position");
    expect(points.count).toBe(new EdgesGeometry(new BoxGeometry(1, 1, 1)).getAttribute("position").count);
    expect(points.count).toBe(24);
    for (let index = 0; index < points.count; index += 2) {
      const changed = [0, 1, 2].filter((axis) => points.getComponent(index, axis) !== points.getComponent(index + 1, axis));
      expect(changed).toHaveLength(1);
    }
  });

  for (const row of fixture.cases as Case[]) {
    it(`places ${row.name}`, () => {
      const { position, size, rotation } = world3dPreviewBoxTransform(row);
      const matrix = new Matrix4().compose(new Vector3(...position), new Quaternion().setFromEuler(new Euler(...rotation)), new Vector3(...size));
      const corners = [-0.5, 0.5].flatMap((x) => [-0.5, 0.5].flatMap((y) => [-0.5, 0.5].map((z) => new Vector3(x, y, z).applyMatrix4(matrix))));
      for (const axis of [0, 1, 2]) {
        expect(Math.min(...corners.map((corner) => corner.getComponent(axis)))).toBeCloseTo(row.low[axis]!, 9);
        expect(Math.max(...corners.map((corner) => corner.getComponent(axis)))).toBeCloseTo(row.high[axis]!, 9);
      }
    });
  }
});

type Point = [number, number, number];
type PreviewElement = NonNullable<ReturnType<typeof EngagementPreviewLayer>>;

describe("gesture preview resources", () => {
  it("reuses one segment geometry while drawing every pair of endpoints", () => {
    let shared: BufferGeometry | undefined;
    for (const { from, to } of fixture.segments as { from: Point; to: Point }[]) {
      const preview = EngagementPreviewLayer({ items: [{ kind: "segment", from, to }], color: "#123456", toneHex: resolveWorld3dToneHex })!;
      const line = preview.props.children[0] as PreviewElement;
      expect(line.type).toBe("lineSegments");
      expect(line.props.dispose).toBeUndefined();
      expect(line.props.children.type).toBe("lineBasicMaterial");
      const geometry = line.props.geometry as BufferGeometry;
      shared ??= geometry;
      expect(geometry).toBe(shared);
      const object = new LineSegments(geometry, new LineBasicMaterial());
      object.position.set(...(line.props.position as Point));
      object.scale.set(...(line.props.scale as Point));
      const vertices = geometry.getAttribute("position");
      const ends = [0, 1].map((index) => object.localToWorld(new Vector3().fromBufferAttribute(vertices, index)).toArray());
      expect(ends).toEqual([from, to]);
      object.material.dispose();
    }
  });

  it("lets the renderer dispose box materials while retaining the shared geometry", () => {
    const preview = EngagementPreviewLayer({ items: [{ kind: "box-preview", cornerA: [0, 0, 0], cornerB: [1, 1, 0] }], color: "#123456", toneHex: resolveWorld3dToneHex })!;
    const box = preview.props.children[0] as PreviewElement;
    const { box: solid, edges } = world3dPreviewUnitBox();
    for (const [index, geometry] of [solid, edges].entries()) {
      const node = box.props.children[index] as PreviewElement;
      expect(node.props.dispose).toBeUndefined();
      expect(node.props.geometry).toBe(geometry);
      expect(node.props.children.type).toBe(index === 0 ? "meshBasicMaterial" : "lineBasicMaterial");
    }
  });
});
